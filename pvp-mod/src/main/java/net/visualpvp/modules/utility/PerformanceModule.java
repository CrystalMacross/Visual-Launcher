package net.visualpvp.modules.utility;

import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.perf.StartupTweaks;
import net.visualpvp.setting.BoolSetting;

/**
 * FPS and frame-pacing optimisations. Every switch is a small, self-contained
 * change that removes work the game does without visible benefit.
 */
public class PerformanceModule extends Module {
	private static PerformanceModule instance;

	public final BoolSetting particlePhysics = bool("Fast Particle Physics", true);
	public final BoolSetting particleLight = bool("Particle Light Cache", true);
	public final BoolSetting ambientSpread = bool("Smooth Ambient Particles", true);
	public final BoolSetting signCulling = bool("Sign Text Culling", true);
	public final BoolSetting leanAudio = bool("Lean Audio Updates", true);
	public final BoolSetting skipYield = bool("Skip Frame Yield", true);
	public final BoolSetting preciseLimiter = bool("Precise FPS Limiter", true);
	public final BoolSetting timerResolution = bool("Windows Timer Resolution", true);
	public final BoolSetting gcHeadroom = bool("GC Headroom (restart)", true);

	public PerformanceModule() {
		super("Performance", "More FPS and smoother frame times", Category.UTILITY, true);
		instance = this;
	}

	private static boolean on(BoolSetting s) {
		PerformanceModule m = instance;
		return m != null && m.isEnabled() && s.on();
	}

	public static boolean particlePhysics() { return instance != null && on(instance.particlePhysics); }
	public static boolean particleLight() { return instance != null && on(instance.particleLight); }
	public static boolean ambientSpread() { return instance != null && on(instance.ambientSpread); }
	public static boolean signCulling() { return instance != null && on(instance.signCulling); }
	public static boolean leanAudio() { return instance != null && on(instance.leanAudio); }
	public static boolean skipYield() { return instance != null && on(instance.skipYield) && Runtime.getRuntime().availableProcessors() > 4; }
	public static boolean preciseLimiter() { return instance != null && on(instance.preciseLimiter); }

	/** Startup-only tweaks; called once after the config is loaded. */
	public void applyStartup() {
		if (!isEnabled()) return;
		if (gcHeadroom.on()) StartupTweaks.gcHeadroom();
		if (timerResolution.on()) StartupTweaks.raiseTimerResolution();
	}

	@Override
	public void onTick() {
		// the timer resolution can be toggled live
		if (isEnabled() && timerResolution.on()) StartupTweaks.raiseTimerResolution();
		else StartupTweaks.releaseTimerResolution();
	}

	@Override
	protected void onDisable() { StartupTweaks.releaseTimerResolution(); }
}
