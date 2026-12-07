package net.cpvpessentials;

import org.lwjgl.glfw.GLFW;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.mojang.blaze3d.platform.InputConstants;

import net.cpvpessentials.config.CpvpConfig;
import net.cpvpessentials.feature.CrystalOptimizer;
import net.cpvpessentials.feature.DamageTint;
import net.cpvpessentials.feature.TotemTweaks;
import net.cpvpessentials.gui.CpvpScreen;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.command.v2.ClientCommandManager;
import net.fabricmc.fabric.api.client.command.v2.ClientCommandRegistrationCallback;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientLifecycleEvents;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.fabricmc.fabric.api.client.networking.v1.ClientPlayConnectionEvents;
import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry;
import net.fabricmc.fabric.api.client.rendering.v1.hud.VanillaHudElements;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.resources.Identifier;

public final class CpvpEssentials implements ClientModInitializer {
	public static final String MOD_ID = "cpvpessentials";
	public static final String VERSION = "1.1.0";
	public static final Logger LOGGER = LoggerFactory.getLogger("CPVP Essentials");

	private static KeyMapping openKey;
	/** Set by the /cpvp command: the chat screen closes after the command, so the menu opens one tick later. */
	private static boolean openRequested;

	public static Identifier id(String path) {
		return Identifier.fromNamespaceAndPath(MOD_ID, path);
	}

	/** The "open menu" key (Right Shift by default). */
	public static KeyMapping openKey() {
		return openKey;
	}

	@Override
	public void onInitializeClient() {
		CpvpConfig.load();

		KeyMapping.Category category = KeyMapping.Category.register(id("main"));
		openKey = KeyBindingHelper.registerKeyBinding(
				new KeyMapping("key.cpvpessentials.open", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_RIGHT_SHIFT, category));

		ClientCommandRegistrationCallback.EVENT.register((dispatcher, registryAccess) -> dispatcher.register(
				ClientCommandManager.literal("cpvp").executes(context -> {
					openRequested = true;
					return 1;
				})));

		HudElementRegistry.attachElementAfter(VanillaHudElements.MISC_OVERLAYS, id("damage_tint"), DamageTint::renderHud);

		ClientTickEvents.END_CLIENT_TICK.register(CpvpEssentials::onEndTick);
		ClientPlayConnectionEvents.JOIN.register((handler, sender, client) -> {
			TotemTweaks.reset();
			CrystalOptimizer.reset();
		});
		ClientPlayConnectionEvents.DISCONNECT.register((handler, client) -> {
			TotemTweaks.reset();
			CrystalOptimizer.reset();
		});
		ClientLifecycleEvents.CLIENT_STOPPING.register(client -> CpvpConfig.saveNow());

		LOGGER.info("CPVP Essentials {} loaded - press Right Shift in game or type /cpvp", VERSION);
	}

	private static void onEndTick(Minecraft client) {
		while (openKey.consumeClick()) {
			if (client.screen == null) {
				client.setScreen(new CpvpScreen(null));
			}
		}
		if (openRequested) {
			openRequested = false;
			if (client.screen == null) {
				client.setScreen(new CpvpScreen(null));
			}
		}
		DamageTint.tick();
		CrystalOptimizer.tick(client);
		CpvpConfig.tick();
	}
}
