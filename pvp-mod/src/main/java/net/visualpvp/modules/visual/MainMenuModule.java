package net.visualpvp.modules.visual;

import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.BoolSetting;

public class MainMenuModule extends Module {
	public final BoolSetting particles = bool("Particles", true);

	public MainMenuModule() { super("Custom Main Menu", "Client styled title screen", Category.VISUAL, true); }
}
