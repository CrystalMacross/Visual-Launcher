package net.visualpvp.test;

import net.fabricmc.fabric.api.client.gametest.v1.FabricClientGameTest;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.minecraft.client.gui.screens.TitleScreen;
import net.visualpvp.VisualPvP;
import net.visualpvp.gui.ClickGuiScreen;
import net.visualpvp.gui.HudEditorScreen;
import net.visualpvp.gui.MainMenuScreen;
import net.visualpvp.hud.HudModule;
import net.visualpvp.module.Module;
import net.visualpvp.modules.hud.*;
import net.visualpvp.modules.pvp.*;
import net.visualpvp.modules.visual.*;
import net.visualpvp.util.CombatTracker;
import org.lwjgl.glfw.GLFW;

public class VisualPvPClientTest implements FabricClientGameTest {
	private static void check(boolean condition, String message) {
		if (!condition) throw new AssertionError(message);
	}

	private static void setField(Object target, String name, Object value) {
		try {
			var f = target.getClass().getDeclaredField(name);
			f.setAccessible(true);
			f.set(target, value);
		} catch (ReflectiveOperationException e) {
			throw new AssertionError(e);
		}
	}

	/** A tiny resource pack: red totem, blue end crystal item, packed inside a top-level folder. */
	private static java.nio.file.Path makeStylePack() {
		try {
			java.nio.file.Path zip = java.nio.file.Files.createTempDirectory("styles").resolve("Test Style.zip");
			try (var out = new java.util.zip.ZipOutputStream(java.nio.file.Files.newOutputStream(zip))) {
				out.putNextEntry(new java.util.zip.ZipEntry("Test Style/pack.mcmeta"));
				out.write("{\"pack\":{\"description\":\"test\",\"min_format\":75,\"max_format\":75}}".getBytes());
				out.closeEntry();
				write(out, "Test Style/assets/minecraft/textures/item/totem_of_undying.png", 0xFFE0303A);
				write(out, "Test Style/assets/minecraft/textures/item/end_crystal.png", 0xFF3A7BE0);
				writeCrystalEntity(out, "Test Style/assets/minecraft/textures/entity/end_crystal/end_crystal.png");
				write(out, "Test Style/assets/minecraft/textures/block/stone.png", 0xFF00FF00); // not a style category
			}
			return zip;
		} catch (java.io.IOException e) {
			throw new AssertionError(e);
		}
	}

	/** Second pack: purple anchor faces and obsidian, pack root at the top level. */
	private static java.nio.file.Path makeAnchorPack() {
		try {
			java.nio.file.Path zip = java.nio.file.Files.createTempDirectory("styles2").resolve("Neon Anchor.zip");
			try (var out = new java.util.zip.ZipOutputStream(java.nio.file.Files.newOutputStream(zip))) {
				write(out, "assets/minecraft/textures/block/respawn_anchor_top.png", 0xFFB45CF6);
				write(out, "assets/minecraft/textures/block/respawn_anchor_side4.png", 0xFF2A1C48);
				write(out, "assets/minecraft/textures/block/obsidian.png", 0xFF1A1030);
			}
			return zip;
		} catch (java.io.IOException e) {
			throw new AssertionError(e);
		}
	}

	/** 64x32 end crystal atlas: pink translucent glass at (0,0), cyan core at (32,0). */
	private static void writeCrystalEntity(java.util.zip.ZipOutputStream out, String name) throws java.io.IOException {
		var img = new java.awt.image.BufferedImage(64, 32, java.awt.image.BufferedImage.TYPE_INT_ARGB);
		for (int y = 0; y < 16; y++) for (int x = 0; x < 32; x++) {
			boolean edge = x % 8 == 0 || x % 8 == 7 || y % 8 == 0 || y % 8 == 7;
			img.setRGB(x, y, edge ? 0xFFFF5FD2 : 0x40FF5FD2);
		}
		for (int y = 0; y < 16; y++) for (int x = 32; x < 64; x++) img.setRGB(x, y, 0xFF22E0F0);
		var bytes = new java.io.ByteArrayOutputStream();
		javax.imageio.ImageIO.write(img, "png", bytes);
		out.putNextEntry(new java.util.zip.ZipEntry(name));
		out.write(bytes.toByteArray());
		out.closeEntry();
	}

	private static void write(java.util.zip.ZipOutputStream out, String name, int argb) throws java.io.IOException {
		var img = new java.awt.image.BufferedImage(16, 16, java.awt.image.BufferedImage.TYPE_INT_ARGB);
		for (int y = 2; y < 14; y++) for (int x = 3; x < 13; x++) img.setRGB(x, y, argb);
		var bytes = new java.io.ByteArrayOutputStream();
		javax.imageio.ImageIO.write(img, "png", bytes);
		out.putNextEntry(new java.util.zip.ZipEntry(name));
		out.write(bytes.toByteArray());
		out.closeEntry();
	}

	@Override
	public void runTest(ClientGameTestContext ctx) {
		// 1. custom title screen replaces the vanilla one
		ctx.setScreen(() -> new TitleScreen(false));
		ctx.waitForScreen(MainMenuScreen.class);
		ctx.waitTicks(20);
		ctx.takeScreenshot("01-main-menu");

		ctx.setScreen(() -> new ClickGuiScreen(new MainMenuScreen()));
		ctx.waitTicks(10);
		ctx.takeScreenshot("02-clickgui-all");
		if (System.getenv("VISUALPVP_HIRES") != null) {
			// GUI scale 4 at 1080p: check crisp text and layout, then stop
			ctx.getInput().resizeWindow(1920, 1080);
			ctx.waitTicks(10);
			ctx.takeScreenshot("hires-clickgui");
			ctx.setScreen(MainMenuScreen::new);
			ctx.waitTicks(30);
			ctx.takeScreenshot("hires-main-menu");
			MainMenuScreen.showVanilla = true;
			ctx.setScreen(() -> new TitleScreen(false));
			ctx.waitForScreen(TitleScreen.class);
			return;
		}

		try (TestSingleplayerContext sp = ctx.worldBuilder().create()) {
			sp.getClientWorld().waitForChunksRender();
			sp.getServer().runCommand("time set day");
			sp.getServer().runCommand("weather clear");
			sp.getServer().runCommand("gamerule doDaylightCycle false");
			sp.getServer().runCommand("item replace entity @p armor.head with diamond_helmet");
			sp.getServer().runCommand("item replace entity @p armor.chest with netherite_chestplate");
			sp.getServer().runCommand("item replace entity @p armor.legs with diamond_leggings");
			sp.getServer().runCommand("item replace entity @p armor.feet with iron_boots");
			sp.getServer().runCommand("item replace entity @p weapon.mainhand with diamond_sword");
			sp.getServer().runCommand("give @p totem_of_undying 3");
			sp.getServer().runCommand("effect give @p speed 300 1");
			sp.getServer().runCommand("effect give @p strength 120 0");
			ctx.runOnClient(mc -> {
				VisualPvP.get(CompassModule.class).setEnabled(true);
				VisualPvP.get(ClockModule.class).setEnabled(true);
				VisualPvP.get(TotemModule.class).setEnabled(true);
				VisualPvP.get(WatermarkModule.class).setEnabled(true);
			});
			sp.getServer().runCommand("xp set @p 25 levels");
			ctx.waitTicks(40);
			ctx.getInput().holdKey(mc -> mc.keyUp);
			ctx.getInput().holdMouse(GLFW.GLFW_MOUSE_BUTTON_RIGHT);
			ctx.waitTicks(3);
			ctx.takeScreenshot("03-hud");
			ctx.getInput().releaseKey(mc -> mc.keyUp);
			ctx.getInput().releaseMouse(GLFW.GLFW_MOUSE_BUTTON_RIGHT);

			// styles: upload a pack zip (root in a sub folder), pick it for totem + crystal, apply
			java.nio.file.Path zip = makeStylePack();
			ctx.runOnClient(mc -> {
				net.visualpvp.styles.StyleManager.importFiles(java.util.List.of(zip));
				net.visualpvp.styles.StyleManager.select(net.visualpvp.styles.StyleCategory.TOTEM, "Test Style.zip");
				net.visualpvp.styles.StyleManager.select(net.visualpvp.styles.StyleCategory.CRYSTAL, "Test Style.zip");
				int files = net.visualpvp.styles.StyleManager.apply(true);
				check(files == 3, "styles pack should contain 3 files, has " + files);
			});
			ctx.waitFor(mc -> mc.getOverlay() == null, 1200);
			ctx.waitTicks(10);
			boolean stylesActive = ctx.computeOnClient(mc -> mc.getResourcePackRepository().getSelectedIds().contains(net.visualpvp.styles.StyleManager.PACK_ID));
			check(stylesActive, "styles pack is not active");
			sp.getServer().runCommand("item replace entity @p hotbar.5 with end_crystal 64");
			ctx.waitTicks(5);
			ctx.takeScreenshot("03b-styles-hotbar");
			java.nio.file.Path zip2 = makeAnchorPack();
			ctx.runOnClient(mc -> net.visualpvp.styles.StyleManager.importFiles(java.util.List.of(zip2)));
			ctx.setScreen(() -> new net.visualpvp.gui.StylesScreen(null));
			ctx.waitTicks(10);
			ctx.takeScreenshot("03c-styles-sword");
			ctx.runOnClient(mc -> setField(mc.screen, "category", net.visualpvp.styles.StyleCategory.ANCHOR));
			ctx.waitTicks(5);
			ctx.takeScreenshot("03d-styles-anchor");
			ctx.runOnClient(mc -> setField(mc.screen, "category", net.visualpvp.styles.StyleCategory.CRYSTAL));
			ctx.waitTicks(5);
			ctx.takeScreenshot("03f-styles-crystal");
			ctx.runOnClient(mc -> setField(mc.screen, "category", net.visualpvp.styles.StyleCategory.TOTEM));
			ctx.waitTicks(5);
			ctx.takeScreenshot("03e-styles-totem");
			ctx.setScreen(() -> null);

			// 2. menu key opens the click GUI
			ctx.getInput().pressKey(GLFW.GLFW_KEY_RIGHT_SHIFT);
			ctx.waitForScreen(ClickGuiScreen.class);
			ctx.waitTicks(15);
			ctx.takeScreenshot("04-clickgui-ingame");
			ctx.runOnClient(mc -> VisualPvP.theme().opacity.set(45.0));
			ctx.waitTicks(5);
			ctx.takeScreenshot("04b-transparent");
			ctx.runOnClient(mc -> VisualPvP.theme().opacity.reset());
			ctx.runOnClient(mc -> ((ClickGuiScreen) mc.screen).openSettings(VisualPvP.get(KeystrokesModule.class)));
			ctx.waitTicks(10);
			ctx.takeScreenshot("05-settings");
			// colour picker + dropdown popover (state set directly, the widgets are drawn by the screen)
			ctx.runOnClient(mc -> {
				ClickGuiScreen s = (ClickGuiScreen) mc.screen;
				s.openSettings(VisualPvP.get(FpsModule.class));
				setField(s, "expandedColor", VisualPvP.get(FpsModule.class).getSettings().stream()
					.filter(x -> x instanceof net.visualpvp.setting.ColorSetting).findFirst().orElseThrow());
				setField(s, "detailScrollTarget", 160f);
			});
			ctx.waitTicks(10);
			ctx.takeScreenshot("05b-color-picker");
			ctx.runOnClient(mc -> {
				ClickGuiScreen s = (ClickGuiScreen) mc.screen;
				setField(s, "expandedColor", null);
				setField(s, "detailScrollTarget", 0f);
				setField(s, "openSelect", VisualPvP.get(FpsModule.class).getSettings().stream()
					.filter(x -> x.name.equals("Brackets")).findFirst().orElseThrow());
			});
			ctx.waitTicks(10);
			ctx.takeScreenshot("05c-dropdown");
			ctx.runOnClient(mc -> {
				ClickGuiScreen s = (ClickGuiScreen) mc.screen;
				setField(s, "openSelect", null);
				VisualPvP.get(FpsModule.class).keybind = GLFW.GLFW_KEY_F;
				setField(s, "detailScrollTarget", 999f);
			});
			ctx.waitTicks(10);
			ctx.takeScreenshot("05d-keybind");
			ctx.runOnClient(mc -> VisualPvP.get(FpsModule.class).keybind = -1);
			ctx.getInput().typeChars("zoom");
			ctx.runOnClient(mc -> mc.setScreen(new ClickGuiScreen(null)));
			ctx.waitTicks(5);
			ctx.getInput().typeChars("sprint");
			ctx.waitTicks(10);
			ctx.takeScreenshot("06-search");

			// 3. HUD editor
			ctx.setScreen(() -> new HudEditorScreen(null));
			ctx.waitTicks(10);
			ctx.takeScreenshot("07-hud-editor");
			ctx.runOnClient(mc -> setField(mc.screen, "selected", VisualPvP.get(KeystrokesModule.class)));
			ctx.waitTicks(5);
			ctx.takeScreenshot("07b-hud-editor-selected");
			ctx.setScreen(() -> null);
			ctx.waitTicks(5);

			// 5. freelook keeps the player rotation while the camera turns
			float yawBefore = ctx.computeOnClient(mc -> mc.player.getYRot());
			ctx.getInput().holdKey(GLFW.GLFW_KEY_LEFT_ALT);
			ctx.waitTicks(3);
			ctx.getInput().moveCursor(400, 0);
			ctx.waitTicks(5);
			ctx.takeScreenshot("08-freelook");
			float yawDuring = ctx.computeOnClient(mc -> mc.player.getYRot());
			boolean active = ctx.computeOnClient(mc -> VisualPvP.get(FreelookModule.class).isActive());
			ctx.getInput().releaseKey(GLFW.GLFW_KEY_LEFT_ALT);
			ctx.waitTicks(3);
			check(active, "freelook did not activate");
			check(Math.abs(yawBefore - yawDuring) < 0.01f, "player rotated during freelook: " + yawBefore + " -> " + yawDuring);

			// 6. combat: hit colour, crosshair, reach + combo
			ctx.runOnClient(mc -> {
				VisualPvP.get(HitColorModule.class).setEnabled(true);
				VisualPvP.get(CrosshairModule.class).setEnabled(true);
				VisualPvP.get(BlockOutlineModule.class).setEnabled(true);
				VisualPvP.get(HitParticlesModule.class).setEnabled(true);
				VisualPvP.get(HitboxModule.class).setEnabled(true);
			});
			sp.getServer().runCommand("tp @p 0 ~ 0 0 0");
			sp.getServer().runCommand("summon zombie 0 ~ 2.5 {NoAI:1b,Health:200f,Attributes:[{id:\"minecraft:max_health\",base:200}]}");
			ctx.waitTicks(10);
			ctx.runOnClient(mc -> { mc.player.setYRot(0); mc.player.setXRot(10); });
			ctx.waitTicks(3);
			for (int i = 0; i < 3; i++) {
				ctx.getInput().pressMouse(GLFW.GLFW_MOUSE_BUTTON_LEFT);
				ctx.waitTicks(i == 2 ? 2 : 12);
			}
			ctx.takeScreenshot("09-combat");
			sp.getServer().runCommand("item replace entity @p armor.head with air");
			ctx.waitTicks(3);
			ctx.takeScreenshot("09b-armor-hotbar");
			sp.getServer().runCommand("item replace entity @p armor.head with diamond_helmet");
			double reach = ctx.computeOnClient(mc -> CombatTracker.lastReach);
			int combo = ctx.computeOnClient(mc -> CombatTracker.combo);
			check(reach > 0 && reach < 6, "reach not tracked: " + reach);
			check(combo >= 2, "combo not tracked: " + combo);
			// hitboxes: one husk inside reach (coloured), one outside (normal colour)
			sp.getServer().runCommand("kill @e[type=!player]");
			ctx.waitTicks(40);
			sp.getServer().runCommand("tp @p 0 ~ 0 0 15");
			sp.getServer().runCommand("summon husk -0.6 ~ 2.4 {NoAI:1b}");
			sp.getServer().runCommand("summon husk 1.5 ~ 7 {NoAI:1b}");
			ctx.waitTicks(20);
			ctx.takeScreenshot("09a-hitboxes");
			ctx.runOnClient(mc -> {
				var t = VisualPvP.get(TrailModule.class);
				t.setEnabled(true);
				((net.visualpvp.setting.ModeSetting) t.getSettings().get(0)).set("Players & Mobs");
				VisualPvP.get(HitboxModule.class).setEnabled(false);
			});
			for (int i = 0; i <= 12; i++) {
				sp.getServer().runCommand(String.format(java.util.Locale.ROOT, "tp @e[type=husk,limit=1,sort=furthest] %.2f -60 %.2f", -2.5 + i * 0.4, 6 + Math.sin(i * 0.6) * 1.2));
				ctx.waitTick();
			}
			ctx.takeScreenshot("09c-trail");
			ctx.runOnClient(mc -> VisualPvP.get(TrailModule.class).setEnabled(false));

			// 7. visuals: fullbright at night
			ctx.runOnClient(mc -> {
				VisualPvP.get(FullbrightModule.class).setEnabled(true);
				VisualPvP.get(TimeChangerModule.class).setEnabled(true);
			});
			ctx.runOnClient(mc -> {
				var preset = VisualPvP.get(TimeChangerModule.class).getSettings().get(0);
				((net.visualpvp.setting.ModeSetting) preset).set("Night");
			});
			ctx.waitTicks(20);
			ctx.takeScreenshot("10-fullbright-night");
			long dayTime = ctx.computeOnClient(mc -> mc.level.getDayTime());
			check(dayTime == 18000, "time changer not applied: " + dayTime);

			// prediction: crystals vanish on hit, charged anchors clear instantly outside the nether
			ctx.runOnClient(mc -> VisualPvP.get(PredictionModule.class).setEnabled(true));
			sp.getServer().runCommand("effect give @p resistance 120 255");
			sp.getServer().runCommand("kill @e[type=zombie]");
			sp.getServer().runCommand("setblock 0 -61 3 obsidian");
			sp.getServer().runCommand("summon end_crystal 0.5 -60 3.5 {ShowBottom:0b}");
			ctx.waitTicks(10);
			ctx.runOnClient(mc -> { mc.player.setYRot(0); mc.player.setXRot(20); });
			ctx.waitTicks(3);
			boolean crystalGone = ctx.computeOnClient(mc -> {
				var crystal = mc.level.getEntitiesOfClass(net.minecraft.world.entity.boss.enderdragon.EndCrystal.class,
					mc.player.getBoundingBox().inflate(6)).stream().findFirst().orElseThrow(() -> new AssertionError("no crystal"));
				mc.gameMode.attack(mc.player, crystal);
				// hidden and unpickable at once, removed for real when the server confirms
				return net.visualpvp.prediction.CrystalPrediction.isPending(crystal) || crystal.isRemoved();
			});
			check(crystalGone, "crystal was not predicted as broken");
			ctx.waitTicks(10);
			// placement prediction: a crystal appears on the obsidian before the server confirms
						// the first explosion sets the grass on fire; fire on the obsidian would block the placement
			sp.getServer().runCommand("kill @e[type=end_crystal]");
			sp.getServer().runCommand("tp @p 0 -60 0 0 20");
			sp.getServer().runCommand("fill -4 -61 -1 4 -58 7 air replace fire");
			sp.getServer().runCommand("setblock 0 -60 3 air");
			sp.getServer().runCommand("item replace entity @p weapon.offhand with end_crystal 8");
			ctx.waitTicks(10);
			boolean placed = ctx.computeOnClient(mc -> {
				var pos = new net.minecraft.core.BlockPos(0, -61, 3);
				var hit = new net.minecraft.world.phys.BlockHitResult(pos.getCenter(), net.minecraft.core.Direction.UP, pos, false);
				mc.gameMode.useItemOn(mc.player, net.minecraft.world.InteractionHand.OFF_HAND, hit);
				return !mc.level.getEntitiesOfClass(net.minecraft.world.entity.boss.enderdragon.EndCrystal.class,
					new net.minecraft.world.phys.AABB(pos.above())).isEmpty();
			});
			check(placed, "crystal placement was not predicted");
			ctx.waitTicks(10);
			int crystalsAfter = ctx.computeOnClient(mc -> mc.level.getEntitiesOfClass(net.minecraft.world.entity.boss.enderdragon.EndCrystal.class,
				mc.player.getBoundingBox().inflate(6)).size());
			int serverCrystals = ctx.computeOnClient(mc -> mc.getSingleplayerServer().overworld()
				.getEntitiesOfClass(net.minecraft.world.entity.boss.enderdragon.EndCrystal.class, new net.minecraft.world.phys.AABB(-8, -64, -8, 8, -50, 12)).size());
			check(serverCrystals == 1, "server did not place the crystal: " + serverCrystals);
			check(crystalsAfter == 1, "predicted crystal was not replaced by the server one: " + crystalsAfter);
			sp.getServer().runCommand("kill @e[type=end_crystal]");
			sp.getServer().runCommand("item replace entity @p weapon.offhand with air");
			sp.getServer().runCommand("gamerule mobGriefing false");
			sp.getServer().runCommand("effect give @p resistance 60 255");
			sp.getServer().runCommand("setblock 0 -60 3 respawn_anchor[charges=4]");
			ctx.waitTicks(10);
			boolean anchorGone = ctx.computeOnClient(mc -> {
				var pos = new net.minecraft.core.BlockPos(0, -60, 3);
				var hit = new net.minecraft.world.phys.BlockHitResult(pos.getCenter(), net.minecraft.core.Direction.UP, pos, false);
				mc.player.setItemInHand(net.minecraft.world.InteractionHand.MAIN_HAND, net.minecraft.world.item.ItemStack.EMPTY);
				mc.gameMode.useItemOn(mc.player, net.minecraft.world.InteractionHand.MAIN_HAND, hit);
				return net.visualpvp.prediction.AnchorPrediction.isHidden(pos) || mc.level.getBlockState(pos).isAir();
			});
			check(anchorGone, "anchor explosion was not predicted");
			ctx.waitTicks(20);
			sp.getServer().runCommand("item replace entity @p weapon.mainhand with diamond_sword");

			// motion blur while turning
			ctx.runOnClient(mc -> VisualPvP.get(MotionBlurModule.class).setEnabled(true));
			for (int i = 0; i < 6; i++) {
				ctx.getInput().moveCursor(60, 0);
				ctx.waitTick();
			}
			ctx.takeScreenshot("10b-motion-blur");
			ctx.runOnClient(mc -> VisualPvP.get(MotionBlurModule.class).setEnabled(false));

			// zoom onto the zombie
			ctx.getInput().holdKey(GLFW.GLFW_KEY_C);
			ctx.waitTicks(25);
			ctx.takeScreenshot("11-zoom");
			float divisor = ctx.computeOnClient(mc -> VisualPvP.get(ZoomModule.class).divisor());
			ctx.getInput().releaseKey(GLFW.GLFW_KEY_C);
			check(divisor > 3.5f, "zoom not applied: " + divisor);

			// totem tweaks: bigger, half transparent pop
			ctx.runOnClient(mc -> {
				var t = VisualPvP.get(TotemTweaksModule.class);
				t.popSize.set(60.0);
				t.popOpacity.set(40.0);
				mc.gameRenderer.displayItemActivation(new net.minecraft.world.item.ItemStack(net.minecraft.world.item.Items.TOTEM_OF_UNDYING));
			});
			ctx.waitTicks(8);
			ctx.takeScreenshot("13-totem-pop-tweaked");
			ctx.runOnClient(mc -> { var t = VisualPvP.get(TotemTweaksModule.class); t.popSize.reset(); t.popOpacity.reset(); });
			ctx.waitTicks(40);

			// VFX: every effect on the held sword
			sp.getServer().runCommand("time set day");
			sp.getServer().runCommand("tp @p 40 -60 40 180 -5");
			ctx.runOnClient(mc -> VisualPvP.get(net.visualpvp.modules.visual.VfxModule.class).setEnabled(true));
			for (String fx : net.visualpvp.modules.visual.VfxModule.EFFECTS) {
				ctx.runOnClient(mc -> VisualPvP.get(net.visualpvp.modules.visual.VfxModule.class).effect.set(fx));
				ctx.waitTicks(4);
				ctx.takeScreenshot("14-vfx-" + fx.toLowerCase());
			}
			ctx.runOnClient(mc -> VisualPvP.get(net.visualpvp.modules.visual.VfxModule.class).setEnabled(false));

			// shield tweaks: ready colour, then disabled colour with timer
			sp.getServer().runCommand("item replace entity @p weapon.offhand with shield");
			ctx.runOnClient(mc -> {
				var st = VisualPvP.get(net.visualpvp.modules.pvp.ShieldTweaksModule.class);
				st.setEnabled(true);
				st.offsetY.set(-0.08);
			});
			ctx.waitTicks(25);
			ctx.takeScreenshot("15-shield-ready");
			ctx.runOnClient(mc -> mc.player.getCooldowns().addCooldown(mc.player.getOffhandItem(), 100));
			ctx.waitTicks(10);
			ctx.takeScreenshot("15b-shield-disabled");
			int tint = ctx.computeOnClient(mc -> {
				net.visualpvp.modules.pvp.ShieldTweaksModule.setHolder(mc.player.getId());
				int c = net.visualpvp.modules.pvp.ShieldTweaksModule.tint(-1);
				net.visualpvp.modules.pvp.ShieldTweaksModule.clearHolder();
				return c;
			});
			check(tint != -1 && ((tint >> 16) & 0xFF) > ((tint >> 8) & 0xFF), "disabled shield is not tinted red: " + Integer.toHexString(tint));
			sp.getServer().runCommand("item replace entity @p weapon.offhand with air");
			ctx.runOnClient(mc -> VisualPvP.get(net.visualpvp.modules.pvp.ShieldTweaksModule.class).setEnabled(false));

			// performance: sign text close by is still drawn, ambient particles still run
			sp.getServer().runCommand("setblock 0 -60 -2 oak_sign[rotation=0]{front_text:{messages:['\"3434\"','\"Client\"','\"\"','\"\"']}}");
			sp.getServer().runCommand("setblock 1 -60 -2 torch");
			ctx.waitTicks(30);
			ctx.takeScreenshot("16-performance-sign");
			boolean perfOn = ctx.computeOnClient(mc -> net.visualpvp.modules.utility.PerformanceModule.particlePhysics()
				&& net.visualpvp.modules.utility.PerformanceModule.ambientSpread());
			check(perfOn, "performance module is not active by default");

			// per-module toggle key
			ctx.runOnClient(mc -> VisualPvP.get(NightVisionModule.class).keybind = GLFW.GLFW_KEY_K);
			boolean nvBefore = ctx.computeOnClient(mc -> VisualPvP.get(NightVisionModule.class).isEnabled());
			ctx.getInput().holdKeyFor(GLFW.GLFW_KEY_K, 3);
			ctx.waitTicks(2);
			boolean nvAfter = ctx.computeOnClient(mc -> VisualPvP.get(NightVisionModule.class).isEnabled());
			check(nvBefore != nvAfter, "toggle key did not toggle the module");
			ctx.runOnClient(mc -> VisualPvP.get(HurtVignetteModule.class).setEnabled(true));
			sp.getServer().runCommand("time set midnight");
			sp.getServer().runCommand("effect clear @p resistance");
			sp.getServer().runCommand("damage @p 2");
			ctx.waitTicks(2);
			ctx.takeScreenshot("12-night-vision-vignette");
			ctx.runOnClient(mc -> VisualPvP.get(NightVisionModule.class).keybind = -1);

			// every module must survive being toggled and ticked
			ctx.runOnClient(mc -> {
				for (Module m : VisualPvP.modules().all()) { m.toggle(); m.onTick(); m.toggle(); }
				for (HudModule h : VisualPvP.modules().hud()) check(h.width > 0 && h.height > 0, h.name);
			});
			ctx.waitTicks(5);
			// the test framework expects to end on the vanilla title screen
			MainMenuScreen.showVanilla = true;
		}
		ctx.waitForScreen(TitleScreen.class);
	}
}
