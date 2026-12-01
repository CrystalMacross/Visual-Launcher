package net.visualpvp.modules.hud;

import net.visualpvp.hud.TextHudModule;
import net.visualpvp.util.CombatTracker;

public class ComboModule extends TextHudModule {
	public ComboModule() { super("Combo Counter", "Hits in a row without getting hit", true, 0.005, 0.22); }

	@Override
	protected String getText(boolean editor) {
		int c = CombatTracker.combo;
		return c == 0 ? "No Combo" : c + " Combo";
	}
}
