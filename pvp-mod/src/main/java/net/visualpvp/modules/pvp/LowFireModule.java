package net.visualpvp.modules.pvp;

import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.SliderSetting;

public class LowFireModule extends Module {
	public final SliderSetting height = slider("Lower By", 0.3, 0.0, 0.6, 0.05);

	public LowFireModule() { super("Low Fire", "Lowers the fire overlay so you can see", Category.PVP, true); }
}
