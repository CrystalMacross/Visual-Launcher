package net.visualpvp;

import com.mojang.blaze3d.platform.InputConstants;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientLifecycleEvents;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.fabricmc.fabric.api.client.message.v1.ClientReceiveMessageEvents;
import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry;
import net.fabricmc.fabric.api.client.rendering.v1.hud.VanillaHudElements;
import net.fabricmc.fabric.api.event.player.AttackEntityCallback;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.resources.Identifier;
import net.minecraft.world.InteractionResult;
import net.visualpvp.config.ConfigManager;
import net.visualpvp.gui.ClickGuiScreen;
import net.visualpvp.hud.HudRenderer;
import net.visualpvp.module.Module;
import net.visualpvp.module.ModuleManager;
import net.visualpvp.modules.pvp.CrosshairModule;
import net.visualpvp.modules.pvp.HitParticlesModule;
import net.visualpvp.modules.hud.PotionEffectsModule;
import net.visualpvp.modules.utility.AutoGGModule;
import net.visualpvp.modules.utility.ThemeModule;
import net.visualpvp.util.CombatTracker;
import org.lwjgl.glfw.GLFW;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

public class VisualPvP implements ClientModInitializer {
	public static final String MOD_ID = "visualpvp";
	public static final String NAME = "3434 Client";
	public static final Logger LOGGER = LoggerFactory.getLogger(NAME);

	private static ModuleManager modules;
	private static ConfigManager config;
	private static ThemeModule theme;

	public static KeyMapping menuKey;
	public static KeyMapping zoomKey;
	public static KeyMapping freelookKey;
	public static KeyMapping quickSwapA;
	public static KeyMapping quickSwapB;

	@Override
	public void onInitializeClient() {
		modules = new ModuleManager();
		theme = modules.get(ThemeModule.class);
		config = new ConfigManager();
		config.load();

		KeyMapping.Category cat = KeyMapping.Category.register(Identifier.fromNamespaceAndPath(MOD_ID, "main"));
		menuKey = KeyBindingHelper.registerKeyBinding(new KeyMapping("key.visualpvp.menu", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_RIGHT_SHIFT, cat));
		zoomKey = KeyBindingHelper.registerKeyBinding(new KeyMapping("key.visualpvp.zoom", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_C, cat));
		freelookKey = KeyBindingHelper.registerKeyBinding(new KeyMapping("key.visualpvp.freelook", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_LEFT_ALT, cat));
		quickSwapA = KeyBindingHelper.registerKeyBinding(new KeyMapping("key.visualpvp.quickswap_a", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_UNKNOWN, cat));
		quickSwapB = KeyBindingHelper.registerKeyBinding(new KeyMapping("key.visualpvp.quickswap_b", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_UNKNOWN, cat));

		ClientTickEvents.END_CLIENT_TICK.register(this::tick);
		ClientLifecycleEvents.CLIENT_STOPPING.register(c -> config.save());

		Identifier hudId = Identifier.fromNamespaceAndPath(MOD_ID, "hud");
		HudElementRegistry.attachElementBefore(VanillaHudElements.CHAT, hudId, (g, delta) -> HudRenderer.render(g));
		HudElementRegistry.attachElementAfter(VanillaHudElements.MISC_OVERLAYS, Identifier.fromNamespaceAndPath(MOD_ID, "hurt_vignette"),
			(g, delta) -> modules.get(net.visualpvp.modules.visual.HurtVignetteModule.class).render(g));
		HudElementRegistry.replaceElement(VanillaHudElements.CROSSHAIR, vanilla -> (g, delta) -> {
			CrosshairModule c = modules.get(CrosshairModule.class);
			if (c.isEnabled()) c.render(g); else vanilla.render(g, delta);
		});
		HudElementRegistry.replaceElement(VanillaHudElements.STATUS_EFFECTS, vanilla -> (g, delta) -> {
			if (!modules.get(PotionEffectsModule.class).hidesVanilla()) vanilla.render(g, delta);
		});

		net.fabricmc.fabric.api.client.rendering.v1.world.WorldRenderEvents.AFTER_ENTITIES.register(
			ctx -> modules.get(net.visualpvp.modules.visual.TrailModule.class).render(ctx));

		AttackEntityCallback.EVENT.register((player, level, hand, entity, hit) -> {
			if (level.isClientSide() && player == Minecraft.getInstance().player) {
				CombatTracker.onAttack(entity);
				HitParticlesModule hp = modules.get(HitParticlesModule.class);
				if (hp.isEnabled()) hp.onAttack(entity);
			}
			return InteractionResult.PASS;
		});

		ClientReceiveMessageEvents.GAME.register((message, overlay) -> {
			AutoGGModule gg = modules.get(AutoGGModule.class);
			if (!overlay && gg.isEnabled()) gg.onChat(message.getString());
		});

		net.visualpvp.styles.StyleManager.loadSelection();
		modules.get(net.visualpvp.modules.utility.PerformanceModule.class).applyStartup();
		LOGGER.info("{} loaded with {} modules", NAME, modules.all().size());
	}

	private void tick(Minecraft mc) {
		while (menuKey.consumeClick()) {
			if (mc.screen == null) mc.setScreen(new ClickGuiScreen(null));
		}
		CombatTracker.tick();
		net.visualpvp.prediction.CrystalPrediction.tick(mc);
		net.visualpvp.prediction.AnchorPrediction.tick(mc);
		pollModuleKeys(mc);
		net.visualpvp.modules.pvp.QuickSwapModule qs = modules.get(net.visualpvp.modules.pvp.QuickSwapModule.class);
		while (quickSwapA.consumeClick()) if (qs.isEnabled()) qs.swap(false);
		while (quickSwapB.consumeClick()) if (qs.isEnabled()) qs.swap(true);
		for (Module m : modules.all()) {
			if (!m.isEnabled()) continue;
			try {
				m.onTick();
			} catch (RuntimeException e) {
				LOGGER.error("Module {} failed", m.name, e);
			}
		}
	}

	/** Per-module toggle keys: only while playing (no screen open), on the press edge. */
	private void pollModuleKeys(Minecraft mc) {
		boolean playing = mc.screen == null && mc.player != null;
		for (Module m : modules.all()) {
			if (m.keybind < 0) { m.keyWasDown = false; continue; }
			boolean down = playing && InputConstants.isKeyDown(mc.getWindow(), m.keybind);
			if (down && !m.keyWasDown) {
				m.toggle();
				config.save();
			}
			m.keyWasDown = down;
		}
	}

	public static ModuleManager modules() { return modules; }
	public static ConfigManager config() { return config; }

	public static <T extends Module> T get(Class<T> type) { return modules.get(type); }

	public static int accent() { return theme == null ? 0xFF8B5CF6 : theme.accent.color() | 0xFF000000; }
	public static int accent2() { return theme == null ? 0xFF3B82F6 : theme.accent2.color() | 0xFF000000; }
	public static ThemeModule theme() { return theme; }
}
