package net.visualpvp.modules.hud;

import net.minecraft.client.multiplayer.ServerData;
import net.visualpvp.hud.TextHudModule;

public class ServerModule extends TextHudModule {
	public ServerModule() { super("Server Address", "Shows the server you're playing on", false, 0.005, 0.255); }

	@Override
	protected String getText(boolean editor) {
		ServerData data = mc.getCurrentServer();
		if (data != null) return data.ip;
		return mc.isLocalServer() ? "Singleplayer" : "play.example.net";
	}
}
