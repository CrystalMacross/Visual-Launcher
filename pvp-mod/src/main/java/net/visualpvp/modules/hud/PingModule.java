package net.visualpvp.modules.hud;

import net.minecraft.client.multiplayer.PlayerInfo;
import net.visualpvp.hud.TextHudModule;

public class PingModule extends TextHudModule {
	public PingModule() { super("Ping", "Your latency to the server", true, 0.005, 0.08); }

	@Override
	protected String getText(boolean editor) {
		if (mc.player == null || mc.getConnection() == null) return "0 ms";
		PlayerInfo info = mc.getConnection().getPlayerInfo(mc.player.getUUID());
		return (info == null ? 0 : info.getLatency()) + " ms";
	}
}
