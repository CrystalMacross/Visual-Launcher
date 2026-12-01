package net.visualpvp.modules.hud;

import net.visualpvp.hud.TextHudModule;
import net.visualpvp.setting.ModeSetting;
import net.visualpvp.util.CpsTracker;

public class CpsModule extends TextHudModule {
	private final ModeSetting buttons = mode("Buttons", "Left | Right", "Left | Right", "Left only");

	public CpsModule() { super("CPS", "Clicks per second counter", true, 0.005, 0.045); }

	@Override
	protected String getText(boolean editor) {
		if (buttons.is("Left only")) return CpsTracker.left() + " CPS";
		return CpsTracker.left() + " | " + CpsTracker.right() + " CPS";
	}
}
