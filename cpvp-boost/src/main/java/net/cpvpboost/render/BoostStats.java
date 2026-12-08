package net.cpvpboost.render;

/**
 * Counters of what CPVP Boost did. Only touched on the render thread; read by the in-game tests and handy for
 * debugging. They never leave the game.
 */
public final class BoostStats {
	/** Entities checked / hidden in the last frame. */
	public static int frameEntitiesChecked;
	public static int frameEntitiesHidden;
	/** Entities handed to the entity renderers in the last frame. */
	public static int frameEntitiesDrawn;
	/** Particles hidden in the last frame. */
	public static int frameParticlesHidden;

	/** Totals since the start of the game. */
	public static long entitiesHidden;
	public static long particlesHidden;
	public static long fastDrawCalls;
	public static long skippedBinds;
	public static long sharedMatrices;

	private BoostStats() {
	}

	static void newFrame() {
		frameEntitiesChecked = 0;
		frameEntitiesHidden = 0;
		frameParticlesHidden = 0;
	}
}
