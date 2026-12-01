package net.visualpvp.modules.hud;

import net.visualpvp.hud.TextHudModule;

public class FpsModule extends TextHudModule {
	public FpsModule() { super("FPS", "Shows your frames per second", true, 0.005, 0.01); }

	@Override
	protected String getText(boolean editor) { return mc.getFps() + " FPS"; }
}
