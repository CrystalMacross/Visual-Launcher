package net.visualpvp.perf;

import com.sun.management.HotSpotDiagnosticMXBean;
import com.sun.management.VMOption;
import com.sun.jna.Function;
import com.sun.jna.NativeLibrary;
import net.visualpvp.VisualPvP;

import java.lang.management.GarbageCollectorMXBean;
import java.lang.management.ManagementFactory;
import java.util.Locale;

/** JVM / OS level tweaks that only need to be applied once. */
public final class StartupTweaks {
	private StartupTweaks() {}

	private static final boolean WINDOWS = System.getProperty("os.name", "").toLowerCase(Locale.ROOT).contains("win");
	private static boolean timerRaised;

	/**
	 * Keeps more free heap around under G1 so the collector runs less often.
	 * Fewer collections means fewer frame-time spikes. Only touches the flags
	 * when the user did not set them on the command line.
	 */
	public static void gcHeadroom() {
		try {
			boolean g1 = false;
			for (GarbageCollectorMXBean gc : ManagementFactory.getGarbageCollectorMXBeans())
				if (gc.getName().startsWith("G1")) g1 = true;
			if (!g1) return;
			HotSpotDiagnosticMXBean hs = ManagementFactory.getPlatformMXBean(HotSpotDiagnosticMXBean.class);
			VMOption min = hs.getVMOption("MinHeapFreeRatio"), max = hs.getVMOption("MaxHeapFreeRatio");
			if (min.getOrigin() != VMOption.Origin.DEFAULT || max.getOrigin() != VMOption.Origin.DEFAULT) return;
			if (!min.isWriteable() || !max.isWriteable()) return;
			// max first: min may never exceed max
			hs.setVMOption("MaxHeapFreeRatio", "85");
			hs.setVMOption("MinHeapFreeRatio", "70");
			VisualPvP.LOGGER.info("[Performance] G1 heap free ratio set to 70-85%");
		} catch (Throwable t) {
			VisualPvP.LOGGER.debug("[Performance] GC headroom not applied", t);
		}
	}

	/**
	 * Windows sleeps in ~15.6 ms steps by default, so the FPS limiter and
	 * VSync-less frame pacing overshoot. timeBeginPeriod(1) makes waits precise.
	 */
	public static void raiseTimerResolution() {
		if (!WINDOWS || timerRaised) return;
		try {
			Function f = NativeLibrary.getInstance("winmm").getFunction("timeBeginPeriod");
			if (f.invokeInt(new Object[]{1}) == 0) {
				timerRaised = true;
				VisualPvP.LOGGER.info("[Performance] Windows timer resolution raised to 1 ms");
			}
		} catch (Throwable t) {
			VisualPvP.LOGGER.debug("[Performance] timer resolution unavailable", t);
		}
	}

	public static void releaseTimerResolution() {
		if (!timerRaised) return;
		timerRaised = false;
		try {
			NativeLibrary.getInstance("winmm").getFunction("timeEndPeriod").invokeInt(new Object[]{1});
		} catch (Throwable ignored) {}
	}
}
