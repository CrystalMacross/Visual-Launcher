package net.cpvpessentials.feature;

import net.cpvpessentials.config.CpvpConfig;

/** "Low Fire" and "No Fire". */
public final class FireTweaks {
	/**
	 * At 100 % lowering the overlay is moved this far down (vanilla puts it at -0.3). The flames of the vanilla
	 * overlay reach about 0.24 above the bottom of the screen on average, so 0.2 leaves only a flicker at 100 % and
	 * roughly half the vanilla height at the default 60 %. Hiding the fire completely is the job of No Fire.
	 */
	private static final float MAX_LOWERING = 0.2f;

	private FireTweaks() {
	}

	/** No Fire: the first person fire overlay is not drawn at all. */
	public static boolean hideOverlay() {
		return CpvpConfig.get().noFire;
	}

	/** Low Fire: how far the overlay is moved down. */
	public static float lowering() {
		CpvpConfig config = CpvpConfig.get();
		return config.lowFire ? config.fireLowering / 100f * MAX_LOWERING : 0f;
	}

	/** Low Fire: multiplier for the overlay opacity. */
	public static float opacity() {
		CpvpConfig config = CpvpConfig.get();
		return config.lowFire ? config.fireOpacity / 100f : 1f;
	}

	/** No Fire option: also hide the flames on burning players and mobs. */
	public static boolean hideEntityFire() {
		CpvpConfig config = CpvpConfig.get();
		return config.noFire && config.hideEntityFire;
	}
}
