package net.visualpvp.modules.visual;

import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.SliderSetting;

public class FullbrightModule extends Module {
	public final SliderSetting brightness = slider("Brightness", 1000, 100, 1500, 50, "%");

	public FullbrightModule() { super("Fullbright", "See in the dark without night vision", Category.VISUAL, false); }
}
