package net.visualpvp.util;

/** Tracks wall-clock delta between frames for animations. */
public final class FrameTimer {
	private long last = System.nanoTime();

	public float tick() {
		long now = System.nanoTime();
		float d = (now - last) / 1_000_000_000f;
		last = now;
		return Math.max(0f, Math.min(d, 0.1f));
	}
}
