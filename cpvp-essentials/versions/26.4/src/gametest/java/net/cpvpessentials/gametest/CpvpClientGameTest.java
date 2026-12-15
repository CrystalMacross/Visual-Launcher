package net.cpvpessentials.gametest;

import java.lang.reflect.Field;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.UUID;
import java.util.concurrent.atomic.AtomicReference;
import java.util.function.Consumer;
import java.util.function.Function;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.mojang.blaze3d.platform.InputConstants;

import net.cpvpessentials.config.CpvpConfig;
import net.cpvpessentials.feature.ShieldTweaks;
import net.cpvpessentials.feature.TotemTweaks;
import net.cpvpessentials.gui.CpvpScreen;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.gametest.v1.FabricClientGameTest;
import net.fabricmc.fabric.api.client.gametest.v1.TestInput;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestServerContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.minecraft.client.multiplayer.chat.GuiMessage;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.components.ChatComponent;
import net.minecraft.client.gui.screens.ChatScreen;
import net.minecraft.client.gui.screens.DeathScreen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.sounds.SoundEventListener;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.boss.enderdragon.EndCrystal;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.RespawnAnchorBlock;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.EntityHitResult;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;

/**
 * Starts a real client and checks every feature of CPVP Essentials in a test world. Screenshots end up in
 * {@code build/run/clientGameTest/screenshots}.
 */
public class CpvpClientGameTest implements FabricClientGameTest {
	private static final Logger LOG = LoggerFactory.getLogger("CPVP-Test");
	private static final String EXPLODE = "minecraft:entity.generic.explode";
	private static final String TOTEM = "minecraft:item.totem.use";

	/** Every sound the sound engine was asked to play (filled on the client thread). */
	private final List<String> sounds = Collections.synchronizedList(new ArrayList<>());

	/**
	 * Runs once at the end of the next client tick (on the client thread): after the clicks of that tick, before the
	 * server has answered them. The test server only handles packets after the client tick.
	 */
	private static Consumer<Minecraft> endOfTick;

	@Override
	public void runTest(ClientGameTestContext context) {
		context.waitForScreen(TitleScreen.class);
		context.runOnClient(mc -> mc.getSoundManager().addListener(
				(SoundEventListener) (sound, accessor, range, loaded) -> sounds.add(sound.getIdentifier().toString())));
		context.runOnClient(mc -> ClientTickEvents.END_CLIENT_TICK.register(client -> {
			Consumer<Minecraft> probe = endOfTick;
			if (probe != null) {
				endOfTick = null;
				probe.accept(client);
			}
		}));

		menuOnTitleScreen(context);
		inWorld(context);
		germanMenu(context);
	}

	// ---- menu ---------------------------------------------------------------------------------------

	private void menuOnTitleScreen(ClientGameTestContext context) {
		TestInput input = context.getInput();
		input.resizeWindow(1920, 1080);

		for (int scale : new int[] { 3, 2, 4 }) {
			setGuiScale(context, scale);
			context.setScreen(() -> new CpvpScreen(null));
			settle(context, 900);
			context.takeScreenshot("menu-1080p-gui" + scale);
			context.setScreen(() -> null);
			context.waitTick();
		}

		// Walk through all pages with the keyboard.
		setGuiScale(context, 3);
		context.runOnClient(mc -> CpvpConfig.get().lastPage = "crystal_optimizer");
		context.setScreen(() -> new CpvpScreen(null));
		settle(context, 700);
		context.takeScreenshot("page-crystal_optimizer");
		String[] pages = { "anchor_optimizer", "no_explosion_sounds", "low_fire", "low_shield", "no_explosion_particles", "no_fire",
				"motion_blur", "damage_tint", "totem_tweaks" };
		for (String page : pages) {
			input.pressKey(InputConstants.KEY_DOWN);
			settle(context, 450);
			check(page.equals(context.computeOnClient(mc -> CpvpConfig.get().lastPage)), "arrow down selects " + page);
			context.takeScreenshot("page-" + page);
			checkFits(context, page);
		}

		// Settings written by the CPVP Launcher while the game runs are picked up within about a second.
		context.runOnClient(mc -> {
			try {
				java.nio.file.Path file = CpvpConfig.path();
				com.google.gson.JsonObject json = com.google.gson.JsonParser.parseString(java.nio.file.Files.readString(file)).getAsJsonObject();
				json.addProperty("hitStrength", 77);
				json.addProperty("motionBlur", true);
				java.nio.file.Files.writeString(file, json.toString());
				java.nio.file.Files.setLastModifiedTime(file, java.nio.file.attribute.FileTime.fromMillis(System.currentTimeMillis() + 5000));
			} catch (java.io.IOException e) {
				throw new RuntimeException(e);
			}
		});
		settle(context, 2500);
		check(context.computeOnClient(mc -> CpvpConfig.get().hitStrength == 77 && CpvpConfig.get().motionBlur),
				"settings changed on disk (by the launcher) are reloaded while the game runs");
		context.runOnClient(mc -> {
			CpvpConfig.get().hitStrength = 40;
			CpvpConfig.get().motionBlur = false;
			CpvpConfig.saveNow();
		});

		// Mouse: click a sidebar entry (No Explosion Sounds, the third one), then the master switch and drag a slider.
		Layout l = layout(context);
		click(context, l.sidebarX() + 40, l.entryY(2) + l.entryH() / 2);
		settle(context, 400);
		check("no_explosion_sounds".equals(context.computeOnClient(mc -> CpvpConfig.get().lastPage)), "click on sidebar entry selects the page");

		// the window fits each page, so its position is read again for the new page
		l = layout(context);
		boolean before = context.computeOnClient(mc -> CpvpConfig.get().noExplosionSounds);
		click(context, l.switchX(), l.switchY());
		settle(context, 300);
		check(context.computeOnClient(mc -> CpvpConfig.get().noExplosionSounds) != before, "master switch toggles the module");
		context.takeScreenshot("master-switch-off");
		click(context, l.switchX(), l.switchY());
		settle(context, 300);
		check(context.computeOnClient(mc -> CpvpConfig.get().noExplosionSounds) == before, "master switch toggles back");

		// The volume slider is the first setting row: drag it to the middle.
		l = layout(context);
		int sliderY = l.firstSliderY();
		double scale = guiScale(context);
		input.setCursorPos((l.contentX() + 2) * scale, sliderY * scale);
		input.holdMouse(InputConstants.MOUSE_BUTTON_LEFT);
		context.waitTick();
		input.setCursorPos((l.contentX() + l.contentW() / 2.0) * scale, sliderY * scale);
		context.waitTick();
		input.releaseMouse(InputConstants.MOUSE_BUTTON_LEFT);
		settle(context, 300);
		int volume = context.computeOnClient(mc -> CpvpConfig.get().explosionVolume);
		check(volume >= 40 && volume <= 60, "dragging the slider to the middle gives about 50% (got " + volume + ")");
		context.takeScreenshot("slider-dragged");
		context.runOnClient(mc -> CpvpConfig.get().explosionVolume = 0);

		// Hover the close button and close the menu with it.
		input.setCursorPos(l.closeX() * scale, l.closeY() * scale);
		settle(context, 300);
		context.takeScreenshot("close-hover");
		input.pressMouse(InputConstants.MOUSE_BUTTON_LEFT);
		context.waitForScreen(TitleScreen.class);
		LOG.info("[CPVP-TEST] menu on the title screen OK");
	}

	private void germanMenu(ClientGameTestContext context) {
		context.runOnClient(mc -> {
			mc.options.languageCode = "de_de";
			mc.getLanguageManager().setSelected("de_de");
			mc.reloadResourcePacks();
		});
		context.waitFor(mc -> mc.gui.overlay() == null, 20 * 60);
		context.waitForScreen(TitleScreen.class);
		// 1280 x 720 with GUI scale 3 is what "Auto" picks on 720p and 1440p screens: a small 426 x 240 menu.
		setGuiScale(context, 3);
		context.runOnClient(mc -> CpvpConfig.get().lastPage = "totem_tweaks");
		context.setScreen(() -> new CpvpScreen(null));
		settle(context, 900);
		context.takeScreenshot("menu-german");

		// Nine modules do not fit into this small menu: the module list is scrolled so that the last one is visible.
		Layout l = layout(context);
		check(l.sideScroll() > 0 && l.entryY(8) + l.entryH() <= l.listBottom() && l.entryY(8) >= l.listTop(),
				"the module list scrolls to the selected module (scrolled " + l.sideScroll() + " px)");

		// scroll the page: the description scrolls away together with the settings
		double scale = guiScale(context);
		context.getInput().setCursorPos((l.contentX() + l.contentW() / 2.0) * scale, (l.wy() + l.wh() - 60) * scale);
		context.getInput().scroll(-4);
		settle(context, 500);
		context.takeScreenshot("menu-german-scrolled");
		context.setScreen(() -> null);

		// the page with the longest name
		context.runOnClient(mc -> CpvpConfig.get().lastPage = "no_explosion_particles");
		context.setScreen(() -> new CpvpScreen(null));
		settle(context, 900);
		context.takeScreenshot("menu-german-particles");
		context.setScreen(() -> null);

		// the first page: the module list starts at the top again
		context.runOnClient(mc -> CpvpConfig.get().lastPage = "crystal_optimizer");
		context.setScreen(() -> new CpvpScreen(null));
		settle(context, 900);
		context.takeScreenshot("menu-german-crystal");
		check(layout(context).sideScroll() == 0, "the module list is not scrolled on the first page");
		context.setScreen(() -> null);

		// the smallest menu Minecraft can have: 320 x 240
		context.getInput().resizeWindow(960, 720);
		setGuiScale(context, 3);
		context.runOnClient(mc -> CpvpConfig.get().lastPage = "damage_tint");
		context.setScreen(() -> new CpvpScreen(null));
		settle(context, 900);
		context.takeScreenshot("menu-german-smallest");
		// hovering a shortened module name shows the full name
		Layout small = layout(context);
		double smallScale = guiScale(context);
		context.getInput().setCursorPos((small.sidebarX() + 40) * smallScale, (small.entryY(2) + 8) * smallScale);
		settle(context, 400);
		context.takeScreenshot("menu-german-smallest-tooltip");
		context.setScreen(() -> null);
		context.getInput().resizeWindow(1280, 720);
		context.runOnClient(mc -> {
			mc.options.languageCode = "en_us";
			mc.getLanguageManager().setSelected("en_us");
		});
	}

	// ---- in world ------------------------------------------------------------------------------------

	private void inWorld(ClientGameTestContext context) {
		// The test server ticks in lockstep with the client. With software rendering a big window makes the client
		// slower than 20 FPS, the server then never "has time" for chunk loading and the world never finishes
		// loading. So the world is created in a tiny window and the window is enlarged afterwards.
		context.getInput().resizeWindow(480, 270);
		setGuiScale(context, 1);
		try (TestSingleplayerContext sp = context.worldBuilder().create()) {
			sp.getConnection().waitForChunksRender();
			context.getInput().resizeWindow(1280, 720);
			setGuiScale(context, 2);
			context.waitTicks(5);
			sp.getConnection().waitForChunksRender();
			TestServerContext server = sp.getServer();
			server.runCommand("time set noon");
			server.runCommand("gamerule show_death_messages false");
			server.runCommand("gamerule natural_health_regeneration false");
			context.waitTicks(10);
			context.takeScreenshot("world");

			openWithKeyAndCommand(context);
			explosions(context, server);
			fire(context, server);
			lowShield(context, server);
			damageTint(context, server);
			hitColor(context, server);
			totems(context, server);
			motionBlur(context);
			optimizers(context, server);
		}
	}

	private void openWithKeyAndCommand(ClientGameTestContext context) {
		TestInput input = context.getInput();
		input.pressKey(InputConstants.KEY_RSHIFT);
		context.waitForScreen(CpvpScreen.class);
		settle(context, 900);
		context.takeScreenshot("menu-ingame");
		input.pressKey(InputConstants.KEY_RSHIFT);
		context.waitForScreen(null);
		LOG.info("[CPVP-TEST] Right Shift opens and closes the menu");

		input.pressKey(InputConstants.KEY_T);
		context.waitForScreen(ChatScreen.class);
		input.typeChars("/cpvp");
		input.pressKey(InputConstants.KEY_RETURN);
		context.waitForScreen(CpvpScreen.class);
		LOG.info("[CPVP-TEST] /cpvp opens the menu");
		input.pressKey(InputConstants.KEY_ESCAPE);
		context.waitForScreen(null);
	}

	private void explosions(ClientGameTestContext context, TestServerContext server) {
		server.runCommand("gamemode creative @a");
		context.waitTicks(2);

		// 1) defaults: no explosion particles, no explosion sound
		context.runOnClient(mc -> {
			CpvpConfig c = CpvpConfig.get();
			c.noExplosionParticles = true;
			c.hideExplosionDebris = true;
			c.noExplosionSounds = true;
			c.explosionVolume = 0;
		});
		int hidden = explodeCrystal(context, server, "explosion-hidden");
		boolean mutedHeard = sounds.contains(EXPLODE);

		// 2) everything vanilla
		context.runOnClient(mc -> {
			CpvpConfig c = CpvpConfig.get();
			c.noExplosionParticles = false;
			c.noExplosionSounds = false;
		});
		int vanilla = explodeCrystal(context, server, "explosion-vanilla");
		boolean vanillaHeard = sounds.contains(EXPLODE);

		// 3) quiet instead of muted: the sound is played (at 30% volume)
		context.runOnClient(mc -> {
			CpvpConfig c = CpvpConfig.get();
			c.noExplosionParticles = true;
			c.noExplosionSounds = true;
			c.explosionVolume = 30;
		});
		explodeCrystal(context, server, "explosion-quiet");
		boolean quietHeard = sounds.contains(EXPLODE);

		LOG.info("[CPVP-TEST] explosion particles: hidden={} vanilla={}; explosion sound: muted={} vanilla={} quiet={}",
				hidden, vanilla, mutedHeard, vanillaHeard, quietHeard);
		check(vanilla > hidden + 10, "No Explosion Particles removes the explosion particles (" + hidden + " vs " + vanilla + ")");
		if (vanillaHeard) {
			check(!mutedHeard, "No Explosion Sounds mutes the explosion");
			check(quietHeard, "a quiet explosion volume still plays the sound");
		} else {
			LOG.warn("[CPVP-TEST] sound engine is not running here, explosion sound checks skipped");
		}
		context.runOnClient(mc -> {
			CpvpConfig c = CpvpConfig.get();
			c.explosionVolume = 0;
		});
	}

	/** 26.4 lists the particles per kind ("... T <total>"); the total is the last number. */
	private static int particleTotal(String counts) {
		String[] parts = counts.trim().split(" ");
		return Integer.parseInt(parts[parts.length - 1]);
	}

	/** Places an end crystal in front of the player, blows it up and returns the highest particle count seen. */
	private int explodeCrystal(ClientGameTestContext context, TestServerContext server, String screenshot) {
		context.runOnClient(mc -> mc.particleEngine.clearParticles());
		sounds.clear();
		server.runCommand("execute as @p at @s run summon end_crystal ^ ^ ^9 {ShowBottom:0b}");
		context.waitTicks(3);
		server.runCommand("execute as @p at @s run damage @e[type=end_crystal,limit=1,sort=nearest] 1");
		int max = 0;
		for (int i = 0; i < 8; i++) {
			context.waitTick();
			max = Math.max(max, context.computeOnClient(mc -> particleTotal(mc.particleEngine.countParticles())));
			if (i == 2) {
				context.takeScreenshot(screenshot);
			}
		}
		context.waitTicks(30);
		return max;
	}

	private void fire(ClientGameTestContext context, TestServerContext server) {
		server.runCommand("gamemode survival @a");
		server.runCommand("effect give @a fire_resistance infinite 0 true");
		server.runCommand("execute as @p at @s run setblock ~ ~ ~ fire");
		context.waitTicks(10);

		context.runOnClient(mc -> {
			CpvpConfig c = CpvpConfig.get();
			c.lowFire = false;
			c.noFire = false;
		});
		context.waitTicks(2);
		context.takeScreenshot("fire-vanilla");

		context.runOnClient(mc -> CpvpConfig.get().lowFire = true);
		context.waitTicks(2);
		context.takeScreenshot("fire-low");

		context.runOnClient(mc -> CpvpConfig.get().noFire = true);
		context.waitTicks(2);
		context.takeScreenshot("fire-none");
		check(context.computeOnClient(mc -> mc.player.isOnFire()), "the player is burning during the fire test");

		context.runOnClient(mc -> CpvpConfig.get().noFire = false);
		server.runCommand("execute as @p at @s run setblock ~ ~ ~ water");
		context.waitTicks(5);
		server.runCommand("execute as @p at @s run setblock ~ ~ ~ air");
		server.runCommand("effect clear @a");
		context.waitTicks(10);
		LOG.info("[CPVP-TEST] fire overlay screenshots taken");
	}

	/** Low Shield: a shield in the off hand is drawn lower; with the slider at 0 the picture is the vanilla one. */
	private void lowShield(ClientGameTestContext context, TestServerContext server) {
		server.runCommand("gamemode creative @a");
		server.runCommand("item replace entity @p weapon.offhand with minecraft:shield");
		context.waitTicks(10);
		context.runOnClient(mc -> {
			CpvpConfig c = CpvpConfig.get();
			c.lowShield = false;
			c.shieldLowering = 50;
		});
		settle(context, 400);
		context.takeScreenshot("shield-vanilla");
		context.runOnClient(mc -> ShieldTweaks.loweredFrames = 0);
		context.waitTicks(3);
		check(context.computeOnClient(mc -> ShieldTweaks.loweredFrames) == 0, "Low Shield off: the shield stays where vanilla holds it");

		context.runOnClient(mc -> CpvpConfig.get().lowShield = true);
		settle(context, 400);
		context.takeScreenshot("shield-low");
		context.runOnClient(mc -> ShieldTweaks.loweredFrames = 0);
		context.waitTicks(3);
		check(context.computeOnClient(mc -> ShieldTweaks.loweredFrames) > 0, "Low Shield lowers the shield in the off hand");

		context.runOnClient(mc -> {
			CpvpConfig.get().shieldLowering = 0;
			ShieldTweaks.loweredFrames = 0;
		});
		context.waitTicks(3);
		check(context.computeOnClient(mc -> ShieldTweaks.loweredFrames) == 0, "Low Shield at 0% leaves the shield at the vanilla height");
		context.runOnClient(mc -> CpvpConfig.get().shieldLowering = 50);
		server.runCommand("item replace entity @p weapon.offhand with minecraft:air");
		server.runCommand("gamemode survival @a");
		context.waitTicks(5);
	}

	/**
	 * Getting hurt must not paint the edges of the screen red: CPVP Essentials has no hurt vignette (it was removed
	 * in 1.2.0), and vanilla has none either.
	 */
	private void damageTint(ClientGameTestContext context, TestServerContext server) {
		context.runOnClient(mc -> CpvpConfig.get().damageTint = true);
		settle(context, 500);
		double before = edgeRedness(context.takeScreenshot("hurt-before"));
		server.runCommand("damage @p 14 minecraft:generic");
		context.waitTicks(2);
		double hit = edgeRedness(context.takeScreenshot("hurt-hit"));
		settle(context, 1500);
		double low = edgeRedness(context.takeScreenshot("hurt-low-health"));
		float health = context.computeOnClient(mc -> mc.player.getHealth());
		check(health <= 6f, "the player is low on health (" + health + " HP)");
		check(hit - before < 12 && low - before < 12,
				String.format("the screen edges stay free of red when hurt (redness %.1f -> %.1f / %.1f)", before, hit, low));
		server.runCommand("effect give @a instant_health 1 5 true");
		context.waitTicks(20);
	}

	/** How red the outer tenth of a screenshot is: mean of red minus the mean of green and blue, 0-255. */
	private static double edgeRedness(java.nio.file.Path screenshot) {
		try {
			java.awt.image.BufferedImage image = javax.imageio.ImageIO.read(screenshot.toFile());
			int w = image.getWidth();
			int h = image.getHeight();
			int mx = w / 10;
			int my = h / 10;
			double sum = 0;
			int n = 0;
			for (int y = 0; y < h; y += 4) {
				for (int x = 0; x < w; x += 4) {
					if (x >= mx && x < w - mx && y >= my && y < h - my) {
						continue;
					}
					int rgb = image.getRGB(x, y);
					int r = rgb >> 16 & 0xFF;
					int g = rgb >> 8 & 0xFF;
					int b = rgb & 0xFF;
					sum += r - (g + b) / 2.0;
					n++;
				}
			}
			return n == 0 ? 0 : sum / n;
		} catch (java.io.IOException e) {
			throw new RuntimeException(e);
		}
	}

	private void hitColor(ClientGameTestContext context, TestServerContext server) {
		context.runOnClient(mc -> {
			CpvpConfig c = CpvpConfig.get();
			c.damageTint = true;
			c.hitColor = 0x39FF6A;
			c.hitStrength = 45;
		});
		server.runCommand("execute as @p at @s run summon husk ^ ^ ^3 {NoAI:1b,PersistenceRequired:1b,Rotation:[180f,0f]}");
		context.waitTicks(5);
		server.runCommand("damage @e[type=husk,limit=1] 1 minecraft:generic");
		context.waitTicks(2);
		context.takeScreenshot("hit-color-green");
		context.runOnClient(mc -> CpvpConfig.get().damageTint = false);
		context.waitTicks(12);
		server.runCommand("damage @e[type=husk,limit=1] 1 minecraft:generic");
		context.waitTicks(2);
		context.takeScreenshot("hit-color-vanilla");
		server.runCommand("kill @e[type=husk]");
		context.waitTicks(25);
	}

	private void totems(ClientGameTestContext context, TestServerContext server) {
		UUID me = context.computeOnClient(mc -> mc.player.getUUID());
		context.runOnClient(mc -> {
			TotemTweaks.reset();
			CpvpConfig c = CpvpConfig.get();
			c.totemTweaks = true;
			c.totemAnimation = true;
			c.totemAnimationScale = 55;
			c.totemParticles = true;
			c.totemParticleAmount = 60;
			c.totemSound = true;
			c.popCounter = true;
		});
		sounds.clear();
		pop(context, server);
		context.waitTicks(6);
		context.takeScreenshot("totem-pop-small");
		check(context.computeOnClient(mc -> TotemTweaks.pops(me)) == 1, "first pop is counted");
		check(chatContains(context, "popped 1 totem"), "chat shows the first pop");
		boolean totemSoundHeard = sounds.contains(TOTEM);
		context.waitTicks(40);

		// second pop without animation, particles and sound
		context.runOnClient(mc -> {
			CpvpConfig c = CpvpConfig.get();
			c.totemAnimation = false;
			c.totemParticles = false;
			c.totemSound = false;
		});
		sounds.clear();
		pop(context, server);
		context.waitTicks(6);
		context.takeScreenshot("totem-pop-hidden");
		check(context.computeOnClient(mc -> TotemTweaks.pops(me)) == 2, "second pop is counted");
		check(chatContains(context, "popped 2 totems"), "chat shows the second pop");
		if (totemSoundHeard) {
			check(!sounds.contains(TOTEM), "Totem Tweaks mutes the pop sound");
		}

		// death after two pops
		server.runCommand("damage @p 1000 minecraft:generic");
		context.waitForScreen(DeathScreen.class);
		context.waitTicks(5);
		context.takeScreenshot("death-after-pops");
		check(chatContains(context, "died after popping 2 totems"), "chat shows the pops on death");
		check(context.computeOnClient(mc -> TotemTweaks.pops(me)) == 0, "pops are reset on death");
		context.waitTicks(25);
		context.clickScreenButton("deathScreen.respawn");
		context.waitForScreen(null);
		context.waitTicks(20);
		context.runOnClient(mc -> {
			CpvpConfig c = CpvpConfig.get();
			c.totemAnimation = true;
			c.totemParticles = true;
			c.totemSound = true;
		});
		LOG.info("[CPVP-TEST] totem tweaks OK");
	}

	private void pop(ClientGameTestContext context, TestServerContext server) {
		server.runCommand("item replace entity @p weapon.offhand with totem_of_undying");
		context.waitTicks(2);
		server.runCommand("damage @p 40 minecraft:generic");
		context.waitTicks(2);
	}

	private void motionBlur(ClientGameTestContext context) {
		context.runOnClient(mc -> {
			CpvpConfig c = CpvpConfig.get();
			c.motionBlur = true;
			c.motionBlurStrength = 85;
		});
		for (int i = 0; i < 14; i++) {
			context.runOnClient(mc -> mc.player.setYRot(mc.player.getYRot() + 7f));
			context.waitTick();
		}
		context.takeScreenshot("motion-blur-on");
		context.runOnClient(mc -> CpvpConfig.get().motionBlur = false);
		for (int i = 0; i < 14; i++) {
			context.runOnClient(mc -> mc.player.setYRot(mc.player.getYRot() + 7f));
			context.waitTick();
		}
		context.takeScreenshot("motion-blur-off");
		LOG.info("[CPVP-TEST] motion blur screenshots taken");
	}

	// ---- optimizers ----------------------------------------------------------------------------------

	/** Where crystals and anchors are put: on the obsidian floor, two blocks in front of the player. */
	private static final BlockPos TARGET = new BlockPos(8, -60, 10);
	/** A respawn anchor too far away for the server to accept a click on it. */
	private static final BlockPos FAR = new BlockPos(8, -60, 21);
	private static final AABB ARENA = new AABB(-6, -61, -6, 23, -50, 25);

	/** What the client shows: whether a crystal is there, what the crosshair points at and the block at TARGET. */
	private record Seen(boolean crystal, String target, BlockState block) {
	}

	private void optimizers(ClientGameTestContext context, TestServerContext server) {
		// An obsidian floor: crystal and anchor explosions cannot break it, so the test spot stays the same.
		server.runCommand("kill @e[type=!player]");
		server.runCommand("fill -6 -61 -6 22 -61 24 obsidian");
		server.runCommand("fill -6 -60 -6 22 -52 24 air");
		server.runCommand("effect clear @a");
		server.runCommand("attribute @p minecraft:explosion_knockback_resistance base set 1");
		// A click into the game grabs the mouse, and grabbing it blocks attacks until the button is let go once.
		// Grab it now, so that the clicks of the tests count right away.
		context.runOnClient(mc -> mc.mouseHandler.grabMouse());
		context.waitTicks(5);

		crystalOptimizer(context, server);
		anchorOptimizer(context, server);

		server.runCommand("kill @e[type=!player]");
		server.runCommand("fill -6 -60 -6 22 -52 24 air");
		context.runOnClient(mc -> {
			CpvpConfig c = CpvpConfig.get();
			c.crystalOptimizer = true;
			c.crystalGhostProtection = true;
			c.anchorOptimizer = true;
		});
		context.waitTicks(5);
	}

	private void crystalOptimizer(ClientGameTestContext context, TestServerContext server) {
		server.runCommand("gamemode creative @a");
		server.runCommand("item replace entity @p weapon.mainhand with end_crystal 64");
		server.runCommand("item replace entity @p weapon.offhand with air");
		standInFront(context, server);

		// 1) Optimizer on: hit the crystal and place the next one in the same tick, as with 0 ping.
		setCrystalOptimizer(context, true, true);
		int first = summonCrystal(context, server, "");
		Seen seen = clicksInOneTick(context, 1, 1, mc -> seen(mc, first));
		check(!seen.crystal(), "Crystal Optimizer: the hit crystal is gone in the same tick");
		check(seen.target().equals("block " + TARGET.below().toShortString()),
				"Crystal Optimizer: the crosshair moves on to the obsidian at once (" + seen.target() + ")");
		context.waitTicks(2);
		List<Integer> placed = serverCrystals(server);
		check(placed.size() == 1 && placed.getFirst() != first,
				"Crystal Optimizer: hit and place in the same tick puts down the next crystal (" + placed + ")");
		context.takeScreenshot("crystal-optimizer");
		// The server confirmed the hit, so the old crystal must not come back as a ghost.
		context.waitTicks(30);
		check(clientCrystals(context).equals(placed), "a crystal the server broke does not come back");

		// 2) Optimizer off: the right click in the same tick still hits the old crystal and places nothing.
		setCrystalOptimizer(context, false, true);
		int second = summonCrystal(context, server, "");
		seen = clicksInOneTick(context, 1, 1, mc -> seen(mc, second));
		check(seen.crystal(), "without the optimizer the crystal stays until the server answers");
		context.waitTicks(2);
		check(serverCrystals(server).isEmpty(), "without the optimizer no crystal is placed in the same tick");

		// 3) A hit that deals no damage does not break a crystal: Weakness and a bare crystal in hand.
		setCrystalOptimizer(context, true, true);
		server.runCommand("effect give @p weakness infinite 0 true");
		int weak = summonCrystal(context, server, "");
		seen = clicksInOneTick(context, 1, 0, mc -> seen(mc, weak));
		check(seen.crystal(), "a hit without damage (Weakness) is not taken for a break");
		context.waitTicks(2);
		check(serverCrystals(server).equals(List.of(weak)), "the server does not break the crystal either");

		// 4) With a sword the hit deals damage despite Weakness.
		server.runCommand("item replace entity @p weapon.mainhand with diamond_sword");
		context.waitTicks(3);
		seen = clicksInOneTick(context, 1, 0, mc -> seen(mc, weak));
		check(!seen.crystal(), "a sword breaks the crystal despite Weakness: it is gone at once");
		context.waitTicks(2);
		check(serverCrystals(server).isEmpty(), "the server breaks it too");
		server.runCommand("effect clear @a");

		// 5) Ghost crystal protection: the server does not break an invulnerable crystal (survival mode), the client
		// shows it again.
		server.runCommand("gamemode survival @a");
		server.runCommand("item replace entity @p weapon.mainhand with end_crystal 64");
		context.waitTicks(3);
		int ghost = summonCrystal(context, server, "Invulnerable:1b");
		seen = clicksInOneTick(context, 1, 0, mc -> seen(mc, ghost));
		check(!seen.crystal(), "the hit crystal is gone at once");
		context.waitTicks(5);
		check(serverCrystals(server).equals(List.of(ghost)), "the server does not break an invulnerable crystal");
		check(!clientHas(context, ghost), "the client waits for the server before it shows the crystal again");
		context.waitFor(mc -> mc.level.getEntity(ghost) != null, 60);
		context.waitTicks(2);
		check(target(context).equals("entity " + ghost), "ghost crystal protection brings the crystal back and it can be hit again");

		// 6) Without ghost crystal protection it stays hidden.
		setCrystalOptimizer(context, true, false);
		seen = clicksInOneTick(context, 1, 0, mc -> seen(mc, ghost));
		check(!seen.crystal(), "the hit crystal is gone at once");
		context.waitTicks(40);
		check(!clientHas(context, ghost), "without ghost crystal protection the crystal stays hidden");
		server.runCommand("kill @e[type=end_crystal]");
		server.runCommand("gamemode creative @a");
		setCrystalOptimizer(context, true, true);
		context.waitTicks(3);
		LOG.info("[CPVP-TEST] crystal optimizer OK");
	}

	private void anchorOptimizer(ClientGameTestContext context, TestServerContext server) {
		server.runCommand("gamemode creative @a");
		server.runCommand("item replace entity @p weapon.mainhand with respawn_anchor 64");
		standInFront(context, server);

		// 1) Optimizer on: blow the anchor up and put the next one down in the same tick. The test world is the
		// overworld, where a charged anchor explodes when it is used.
		context.runOnClient(mc -> CpvpConfig.get().anchorOptimizer = true);
		placeChargedAnchor(context, server, TARGET);
		check(target(context).equals("block " + TARGET.toShortString()), "the crosshair is on the anchor");
		Seen seen = clicksInOneTick(context, 0, 2, mc -> seen(mc, -1));
		check(anchorCharge(seen.block()) == 0,
				"Anchor Optimizer: the anchor is gone at once and the next one is placed in the same tick (" + seen.block() + ")");
		context.waitTicks(3);
		BlockState onServer = serverBlock(server, TARGET);
		check(anchorCharge(onServer) == 0, "the server blew the charged anchor up and placed the new one (" + onServer + ")");
		check(clientBlock(context, TARGET) == onServer, "client and server agree on the anchor");
		context.takeScreenshot("anchor-optimizer");

		// 2) Optimizer off: the anchor stays on the client until the server answers.
		context.runOnClient(mc -> CpvpConfig.get().anchorOptimizer = false);
		placeChargedAnchor(context, server, TARGET);
		seen = clicksInOneTick(context, 0, 1, mc -> seen(mc, -1));
		check(anchorCharge(seen.block()) == 1, "without the optimizer the charged anchor stays until the server answers");
		context.waitTicks(3);
		check(anchorCharge(serverBlock(server, TARGET)) == -1, "the server blew it up");

		// 3) The server refuses a click from too far away: the client puts the anchor back.
		context.runOnClient(mc -> CpvpConfig.get().anchorOptimizer = true);
		placeChargedAnchor(context, server, FAR);
		BlockState predicted = context.computeOnClient(mc -> {
			Vec3 face = Vec3.atCenterOf(FAR).add(0.0, 0.0, -0.5);
			mc.gameMode.useItemOn(mc.player, InteractionHand.MAIN_HAND, new BlockHitResult(face, Direction.NORTH, FAR, false));
			return mc.level.getBlockState(FAR);
		});
		check(predicted.isAir(), "the anchor is gone on the client at once (" + predicted + ")");
		context.waitTicks(3);
		check(anchorCharge(serverBlock(server, FAR)) == 1, "the server refuses to blow up an anchor out of reach");
		check(anchorCharge(clientBlock(context, FAR)) == 1, "the client shows the anchor again when the server refuses");
		LOG.info("[CPVP-TEST] anchor optimizer OK");
	}

	/** Puts the player in front of TARGET, looking down at it. */
	private static void standInFront(ClientGameTestContext context, TestServerContext server) {
		server.runCommand("tp @p 8.5 -60 8.5 0 40");
		context.waitTicks(5);
	}

	private static void setCrystalOptimizer(ClientGameTestContext context, boolean on, boolean ghostProtection) {
		context.runOnClient(mc -> {
			CpvpConfig c = CpvpConfig.get();
			c.crystalOptimizer = on;
			c.crystalGhostProtection = ghostProtection;
		});
	}

	/** Summons an end crystal on TARGET and returns its id once it is under the crosshair on the client. */
	private static int summonCrystal(ClientGameTestContext context, TestServerContext server, String nbt) {
		server.runCommand("kill @e[type=end_crystal]");
		server.runCommand("summon end_crystal 8.5 -60 10.5 {ShowBottom:0b" + (nbt.isEmpty() ? "" : "," + nbt) + "}");
		context.waitFor(mc -> mc.hitResult instanceof EntityHitResult hit && hit.getEntity() instanceof EndCrystal, 60);
		context.waitTicks(2);
		return context.computeOnClient(mc -> ((EntityHitResult) mc.hitResult).getEntity().getId());
	}

	private static void placeChargedAnchor(ClientGameTestContext context, TestServerContext server, BlockPos pos) {
		server.runCommand("setblock " + pos.getX() + " " + pos.getY() + " " + pos.getZ() + " respawn_anchor[charges=1]");
		context.waitFor(mc -> anchorCharge(mc.level.getBlockState(pos)) == 1, 60);
		context.waitTicks(2);
	}

	/**
	 * Clicks attack and use as often as given within one client tick, the way a fast player does, and returns what
	 * {@code probe} saw at the end of that tick: after the clicks, before the server answered them.
	 */
	private static <T> T clicksInOneTick(ClientGameTestContext context, int attacks, int uses, Function<Minecraft, T> probe) {
		AtomicReference<T> seen = new AtomicReference<>();
		context.runOnClient(mc -> endOfTick = client -> seen.set(probe.apply(client)));
		TestInput input = context.getInput();
		for (int i = 0; i < attacks; i++) {
			input.holdMouse(InputConstants.MOUSE_BUTTON_LEFT);
			input.releaseMouse(InputConstants.MOUSE_BUTTON_LEFT);
		}
		for (int i = 0; i < uses; i++) {
			input.holdMouse(InputConstants.MOUSE_BUTTON_RIGHT);
			input.releaseMouse(InputConstants.MOUSE_BUTTON_RIGHT);
		}
		context.waitTick();
		T value = seen.get();
		if (value == null) {
			throw new AssertionError("the end of tick probe did not run");
		}
		return value;
	}

	private static Seen seen(Minecraft mc, int crystal) {
		return new Seen(mc.level.getEntity(crystal) != null, describe(mc.hitResult), mc.level.getBlockState(TARGET));
	}

	private static String target(ClientGameTestContext context) {
		return context.computeOnClient(mc -> describe(mc.hitResult));
	}

	private static String describe(HitResult hit) {
		if (hit instanceof EntityHitResult entityHit) {
			return "entity " + entityHit.getEntity().getId();
		}
		if (hit instanceof BlockHitResult blockHit && hit.getType() == HitResult.Type.BLOCK) {
			return "block " + blockHit.getBlockPos().toShortString();
		}
		return "nothing";
	}

	/** The charge of a respawn anchor, -1 for any other block. */
	private static int anchorCharge(BlockState state) {
		return state.is(Blocks.RESPAWN_ANCHOR) ? state.getValue(RespawnAnchorBlock.CHARGE) : -1;
	}

	private static boolean clientHas(ClientGameTestContext context, int entityId) {
		return context.computeOnClient(mc -> mc.level.getEntity(entityId) != null);
	}

	private static List<Integer> clientCrystals(ClientGameTestContext context) {
		return context.computeOnClient(mc -> mc.level.getEntitiesOfClass(EndCrystal.class, ARENA).stream().map(Entity::getId).toList());
	}

	private static List<Integer> serverCrystals(TestServerContext server) {
		return server.computeOnServer(s -> s.overworld().getEntitiesOfClass(EndCrystal.class, ARENA).stream().map(Entity::getId).toList());
	}

	private static BlockState clientBlock(ClientGameTestContext context, BlockPos pos) {
		return context.computeOnClient(mc -> mc.level.getBlockState(pos));
	}

	private static BlockState serverBlock(TestServerContext server, BlockPos pos) {
		return server.computeOnServer(s -> s.overworld().getBlockState(pos));
	}

	// ---- helpers -------------------------------------------------------------------------------------

	private static void check(boolean ok, String what) {
		if (!ok) {
			throw new AssertionError("CPVP check failed: " + what);
		}
		LOG.info("[CPVP-TEST] ok: {}", what);
	}

	/** Lets time based animations finish: waits at least {@code millis} of real time. */
	private static void settle(ClientGameTestContext context, long millis) {
		long end = System.nanoTime() + millis * 1_000_000L;
		int ticks = 0;
		while (System.nanoTime() < end || ticks < 5) {
			context.waitTick();
			ticks++;
		}
	}

	private static void setGuiScale(ClientGameTestContext context, int scale) {
		context.runOnClient(mc -> {
			mc.options.guiScale().set(scale);
			mc.resizeGui();
		});
		context.waitTick();
	}

	private static double guiScale(ClientGameTestContext context) {
		return context.computeOnClient(mc -> (double) mc.getWindow().getGuiScale());
	}

	private static void click(ClientGameTestContext context, double guiX, double guiY) {
		double scale = guiScale(context);
		context.getInput().setCursorPos(guiX * scale, guiY * scale);
		context.waitTick();
		context.getInput().pressMouse(InputConstants.MOUSE_BUTTON_LEFT);
	}

	@SuppressWarnings("unchecked")
	private static boolean chatContains(ClientGameTestContext context, String text) {
		return context.computeOnClient(mc -> {
			try {
				Field field = ChatComponent.class.getDeclaredField("allMessages");
				field.setAccessible(true);
				for (GuiMessage message : (List<GuiMessage>) field.get(mc.gui.hud.getChat())) {
					if (message.content().getString().contains(text)) {
						return true;
					}
				}
				return false;
			} catch (ReflectiveOperationException e) {
				throw new RuntimeException(e);
			}
		});
	}

	/** Positions read from the open menu (private fields of {@link CpvpScreen}). */
	private record Layout(int wx, int wy, int ww, int wh, int sideW, int contentX, int contentW, int rowsTop, int entryH,
			int sideScroll) {
		int sidebarX() {
			return wx + 12;
		}

		/** Top of a module entry in the sidebar, where it is drawn right now (the list scrolls in small menus). */
		int entryY(int index) {
			return listTop() + index * (entryH + 2) - sideScroll;
		}

		/** The part of the sidebar the module list is drawn in. */
		int listTop() {
			return wy + 52 + 7 + 4;
		}

		int listBottom() {
			return wy + wh - 30 - 6;
		}

		int switchX() {
			return contentX + contentW - 16;
		}

		int switchY() {
			return wy + 52 + 10 + 2 + 8;
		}

		int closeX() {
			return wx + ww - 12 - 9;
		}

		int closeY() {
			return wy + 17 + 9;
		}

		/** Centre of the track of the first slider on a page (the page must not be scrolled). */
		int firstSliderY() {
			return rowsTop + 17 + 2;
		}
	}

	private static Layout layout(ClientGameTestContext context) {
		return context.computeOnClient(mc -> {
			if (!(mc.gui.screen() instanceof CpvpScreen screen)) {
				throw new AssertionError("the CPVP menu is not open");
			}
			return new Layout(field(screen, "wx"), field(screen, "wy"), field(screen, "ww"), field(screen, "wh"),
					field(screen, "sideW"), field(screen, "contentX"), field(screen, "contentW"), field(screen, "rowsTop"),
					field(screen, "entryH"), field(screen, "sideScrollPx"));
		});
	}

	/** At 1080p every page fits: nothing scrolls, and the window is no taller than the list or the page needs. */
	private static void checkFits(ClientGameTestContext context, String page) {
		String result = context.computeOnClient(mc -> {
			CpvpScreen screen = (CpvpScreen) mc.gui.screen();
			int wh = field(screen, "wh");
			int pageH = field(screen, "pageContentH");
			int modules = moduleCount(screen);
			int need = 52 + 30 + 9 + Math.max(8 + modules * 22, pageH + 33);
			return field(screen, "maxScroll") + " " + field(screen, "sideScrollPx") + " " + (wh - need);
		});
		check(result.equals("0 0 0"), page + " fits the window exactly (scroll, list scroll, spare height: " + result + ")");
	}

	private static int moduleCount(CpvpScreen screen) {
		try {
			Field f = CpvpScreen.class.getDeclaredField("modules");
			f.setAccessible(true);
			return ((List<?>) f.get(screen)).size();
		} catch (ReflectiveOperationException e) {
			throw new AssertionError(e);
		}
	}

	private static int field(CpvpScreen screen, String name) {
		try {
			Field field = CpvpScreen.class.getDeclaredField(name);
			field.setAccessible(true);
			return field.getInt(screen);
		} catch (ReflectiveOperationException e) {
			throw new RuntimeException(e);
		}
	}
}
