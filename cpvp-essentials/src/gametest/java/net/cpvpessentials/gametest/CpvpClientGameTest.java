package net.cpvpessentials.gametest;

import java.lang.reflect.Field;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.UUID;

import org.lwjgl.glfw.GLFW;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import net.cpvpessentials.config.CpvpConfig;
import net.cpvpessentials.feature.TotemTweaks;
import net.cpvpessentials.gui.CpvpScreen;
import net.fabricmc.fabric.api.client.gametest.v1.FabricClientGameTest;
import net.fabricmc.fabric.api.client.gametest.v1.TestInput;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestServerContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.minecraft.client.GuiMessage;
import net.minecraft.client.gui.components.ChatComponent;
import net.minecraft.client.gui.screens.ChatScreen;
import net.minecraft.client.gui.screens.DeathScreen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.sounds.SoundEventListener;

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

	@Override
	public void runTest(ClientGameTestContext context) {
		context.waitForScreen(TitleScreen.class);
		context.runOnClient(mc -> mc.getSoundManager().addListener(
				(SoundEventListener) (sound, accessor, range) -> sounds.add(sound.getIdentifier().toString())));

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
		context.runOnClient(mc -> CpvpConfig.get().lastPage = "no_explosion_sounds");
		context.setScreen(() -> new CpvpScreen(null));
		settle(context, 700);
		String[] pages = { "low_fire", "no_explosion_particles", "no_fire", "motion_blur", "damage_tint", "totem_tweaks" };
		for (String page : pages) {
			input.pressKey(GLFW.GLFW_KEY_DOWN);
			settle(context, 450);
			check(page.equals(context.computeOnClient(mc -> CpvpConfig.get().lastPage)), "arrow down selects " + page);
			context.takeScreenshot("page-" + page);
		}

		// Mouse: click the first sidebar entry, then the master switch and drag a slider.
		Layout l = layout(context);
		click(context, l.sidebarX() + 40, l.entryY(0) + 10);
		settle(context, 400);
		check("no_explosion_sounds".equals(context.computeOnClient(mc -> CpvpConfig.get().lastPage)), "click on sidebar entry selects the page");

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
		input.holdMouse(GLFW.GLFW_MOUSE_BUTTON_LEFT);
		context.waitTick();
		input.setCursorPos((l.contentX() + l.contentW() / 2.0) * scale, sliderY * scale);
		context.waitTick();
		input.releaseMouse(GLFW.GLFW_MOUSE_BUTTON_LEFT);
		settle(context, 300);
		int volume = context.computeOnClient(mc -> CpvpConfig.get().explosionVolume);
		check(volume >= 40 && volume <= 60, "dragging the slider to the middle gives about 50% (got " + volume + ")");
		context.takeScreenshot("slider-dragged");
		context.runOnClient(mc -> CpvpConfig.get().explosionVolume = 0);

		// Hover the close button and close the menu with it.
		input.setCursorPos(l.closeX() * scale, l.closeY() * scale);
		settle(context, 300);
		context.takeScreenshot("close-hover");
		input.pressMouse(GLFW.GLFW_MOUSE_BUTTON_LEFT);
		context.waitForScreen(TitleScreen.class);
		LOG.info("[CPVP-TEST] menu on the title screen OK");
	}

	private void germanMenu(ClientGameTestContext context) {
		context.runOnClient(mc -> {
			mc.options.languageCode = "de_de";
			mc.getLanguageManager().setSelected("de_de");
			mc.reloadResourcePacks();
		});
		context.waitFor(mc -> mc.getOverlay() == null, 20 * 60);
		context.waitForScreen(TitleScreen.class);
		// 1280 x 720 with GUI scale 3 is what "Auto" picks on 720p and 1440p screens: a small 426 x 240 menu.
		setGuiScale(context, 3);
		context.runOnClient(mc -> CpvpConfig.get().lastPage = "totem_tweaks");
		context.setScreen(() -> new CpvpScreen(null));
		settle(context, 900);
		context.takeScreenshot("menu-german");

		// scroll the page: the description scrolls away together with the settings
		Layout l = layout(context);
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
			sp.getClientWorld().waitForChunksRender();
			context.getInput().resizeWindow(1280, 720);
			setGuiScale(context, 2);
			context.waitTicks(5);
			sp.getClientWorld().waitForChunksRender();
			TestServerContext server = sp.getServer();
			server.runCommand("time set noon");
			server.runCommand("gamerule show_death_messages false");
			server.runCommand("gamerule natural_health_regeneration false");
			context.waitTicks(10);
			context.takeScreenshot("world");

			openWithKeyAndCommand(context);
			explosions(context, server);
			fire(context, server);
			damageTint(context, server);
			hitColor(context, server);
			totems(context, server);
			motionBlur(context);
		}
	}

	private void openWithKeyAndCommand(ClientGameTestContext context) {
		TestInput input = context.getInput();
		input.pressKey(GLFW.GLFW_KEY_RIGHT_SHIFT);
		context.waitForScreen(CpvpScreen.class);
		settle(context, 900);
		context.takeScreenshot("menu-ingame");
		input.pressKey(GLFW.GLFW_KEY_RIGHT_SHIFT);
		context.waitForScreen(null);
		LOG.info("[CPVP-TEST] Right Shift opens and closes the menu");

		input.pressKey(GLFW.GLFW_KEY_T);
		context.waitForScreen(ChatScreen.class);
		input.typeChars("/cpvp");
		input.pressKey(GLFW.GLFW_KEY_ENTER);
		context.waitForScreen(CpvpScreen.class);
		LOG.info("[CPVP-TEST] /cpvp opens the menu");
		input.pressKey(GLFW.GLFW_KEY_ESCAPE);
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
			max = Math.max(max, context.computeOnClient(mc -> Integer.parseInt(mc.particleEngine.countParticles())));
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

	private void damageTint(ClientGameTestContext context, TestServerContext server) {
		context.runOnClient(mc -> {
			CpvpConfig c = CpvpConfig.get();
			c.damageTint = true;
			c.damageTintScreen = true;
			c.damageTintFlash = true;
		});
		server.runCommand("damage @p 14 minecraft:generic");
		context.waitTicks(2);
		context.takeScreenshot("damage-tint-hit");
		settle(context, 1500);
		context.takeScreenshot("damage-tint-low-health");
		float health = context.computeOnClient(mc -> mc.player.getHealth());
		check(health < CpvpConfig.get().damageTintHealth, "the player is below the vignette threshold (" + health + " HP)");
		server.runCommand("effect give @a instant_health 1 5 true");
		context.waitTicks(20);
		LOG.info("[CPVP-TEST] damage tint screenshots taken");
	}

	private void hitColor(ClientGameTestContext context, TestServerContext server) {
		context.runOnClient(mc -> {
			CpvpConfig c = CpvpConfig.get();
			c.damageTintEntities = true;
			c.hitColor = 0x39FF6A;
			c.hitStrength = 45;
		});
		server.runCommand("execute as @p at @s run summon husk ^ ^ ^3 {NoAI:1b,PersistenceRequired:1b,Rotation:[180f,0f]}");
		context.waitTicks(5);
		server.runCommand("damage @e[type=husk,limit=1] 1 minecraft:generic");
		context.waitTicks(2);
		context.takeScreenshot("hit-color-green");
		context.runOnClient(mc -> CpvpConfig.get().damageTintEntities = false);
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
			mc.resizeDisplay();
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
		context.getInput().pressMouse(GLFW.GLFW_MOUSE_BUTTON_LEFT);
	}

	@SuppressWarnings("unchecked")
	private static boolean chatContains(ClientGameTestContext context, String text) {
		return context.computeOnClient(mc -> {
			try {
				Field field = ChatComponent.class.getDeclaredField("allMessages");
				field.setAccessible(true);
				for (GuiMessage message : (List<GuiMessage>) field.get(mc.gui.getChat())) {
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
	private record Layout(int wx, int wy, int ww, int wh, int sideW, int contentX, int contentW, int rowsTop) {
		int sidebarX() {
			return wx + 12;
		}

		int entryY(int index) {
			int sh = wh - 52 - 30 - 9;
			int entryH = Math.max(16, Math.min(24, (sh - 8) / 7 - 2));
			return wy + 52 + 7 + 4 + index * (entryH + 2);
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
			return rowsTop + 20 + 2;
		}
	}

	private static Layout layout(ClientGameTestContext context) {
		return context.computeOnClient(mc -> {
			if (!(mc.screen instanceof CpvpScreen screen)) {
				throw new AssertionError("the CPVP menu is not open");
			}
			return new Layout(field(screen, "wx"), field(screen, "wy"), field(screen, "ww"), field(screen, "wh"),
					field(screen, "sideW"), field(screen, "contentX"), field(screen, "contentW"), field(screen, "rowsTop"));
		});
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
