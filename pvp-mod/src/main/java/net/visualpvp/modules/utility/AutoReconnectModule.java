package net.visualpvp.modules.utility;

import net.fabricmc.fabric.api.client.networking.v1.ClientPlayConnectionEvents;
import net.minecraft.client.gui.screens.ConnectScreen;
import net.minecraft.client.gui.screens.DisconnectedScreen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.multiplayer.ServerData;
import net.minecraft.client.multiplayer.resolver.ServerAddress;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.SliderSetting;

/**
 * Reconnects to the last server after a disconnect. The countdown is cancelled as soon as you
 * leave the disconnect screen yourself (Back, Esc, or any other menu).
 */
public class AutoReconnectModule extends Module {
	private static final int MAX_ATTEMPTS = 3;
	private final SliderSetting delay = slider("Delay", 5, 1, 30, 1, "s");
	private ServerData last;
	private int ticks, attempts;
	private boolean counting;

	public AutoReconnectModule() {
		super("Auto Reconnect", "Rejoins the last server after a disconnect", Category.UTILITY, false);
		ClientPlayConnectionEvents.JOIN.register((handler, sender, client) -> {
			last = client.getCurrentServer();
			attempts = 0;
		});
	}

	@Override
	public void onTick() {
		if (mc.getConnection() == null && last != null && mc.screen instanceof DisconnectedScreen && attempts < MAX_ATTEMPTS) {
			if (!counting) { counting = true; ticks = 0; }
			if (++ticks >= delay.i() * 20) {
				counting = false;
				attempts++;
				ServerData data = last;
				ConnectScreen.startConnecting(new TitleScreen(), mc, ServerAddress.parseString(data.ip), data, false, null);
			}
		} else {
			counting = false;
			ticks = 0;
		}
	}
}
