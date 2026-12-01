package net.visualpvp.modules.hud;

import net.visualpvp.hud.TextHudModule;
import net.visualpvp.setting.SliderSetting;
import net.visualpvp.util.CombatTracker;

public class ReachModule extends TextHudModule {
	private final SliderSetting timeout = slider("Hide After", 3, 1, 10, 1, "s");

	public ReachModule() { super("Reach Display", "Distance of your last hit", true, 0.005, 0.185); }

	@Override
	protected String getText(boolean editor) {
		boolean fresh = CombatTracker.lastReach >= 0 && System.currentTimeMillis() - CombatTracker.lastReachTime < timeout.get() * 1000;
		if (!fresh) return editor ? "3.00 blocks" : "Hasn't attacked";
		return String.format(java.util.Locale.ROOT, "%.2f blocks", CombatTracker.lastReach);
	}
}
