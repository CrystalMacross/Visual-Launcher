package net.visualpvp.perf;

import org.lwjgl.glfw.GLFW;

/**
 * Frame limiter with an absolute frame schedule. Vanilla waits "1/fps after the
 * last frame finished", so every late wake-up is lost for good and the average
 * FPS lands below the cap with uneven frame times. Here frames are placed on a
 * fixed grid; the coarse part of the wait sleeps (processing window events),
 * and the last fraction of a millisecond is spun for an exact wake-up.
 */
public final class FrameLimiter {
	private FrameLimiter() {}

	private static final double SPIN = 0.0012;
	private static double next = -1;
	private static int lastFps;

	public static void limit(int fps) {
		double period = 1.0 / fps;
		double now = GLFW.glfwGetTime();
		if (fps != lastFps || next < 0 || now - next > period * 2) {
			// first frame, changed cap, or a long stall: restart the grid
			lastFps = fps;
			next = now + period;
			return;
		}
		next += period;
		double wait;
		while ((wait = next - now) > SPIN) {
			GLFW.glfwWaitEventsTimeout(wait - SPIN);
			now = GLFW.glfwGetTime();
		}
		while (now < next) {
			Thread.onSpinWait();
			now = GLFW.glfwGetTime();
		}
	}
}
