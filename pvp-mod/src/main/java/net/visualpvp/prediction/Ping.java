package net.visualpvp.prediction;

import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.PlayerInfo;

/** Latency helpers shared by the crystal and anchor prediction. */
final class Ping {
	/** Smoothed round trip of our own confirmed predictions, -1 until measured. */
	static double observedRoundTripMs = -1.0;

	private Ping() {}

	static int pingMs() {
		Minecraft mc = Minecraft.getInstance();
		if (mc.player == null || mc.getConnection() == null) return 0;
		PlayerInfo info = mc.getConnection().getPlayerInfo(mc.player.getUUID());
		return info == null ? 0 : Math.max(0, info.getLatency());
	}

	/** Feed a measured hit/place to confirm time. Faster samples are trusted more slowly. */
	static void observe(long ms) {
		if (ms <= 0 || ms > 5000) return;
		if (observedRoundTripMs < 0 || ms > observedRoundTripMs) observedRoundTripMs = ms;
		else observedRoundTripMs = observedRoundTripMs * 0.85 + ms * 0.15;
	}
}
