package net.visualpvp.modules.hud;

import net.visualpvp.hud.TextHudModule;

public class MemoryModule extends TextHudModule {
	public MemoryModule() { super("Memory", "RAM usage of the game", false, 0.005, 0.29); }

	@Override
	protected String getText(boolean editor) {
		Runtime rt = Runtime.getRuntime();
		long used = rt.totalMemory() - rt.freeMemory();
		long max = rt.maxMemory();
		return String.format(java.util.Locale.ROOT, "Mem %d%% %d/%dMB", used * 100 / max, used >> 20, max >> 20);
	}
}
