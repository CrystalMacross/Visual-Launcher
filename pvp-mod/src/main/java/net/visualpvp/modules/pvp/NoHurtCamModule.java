package net.visualpvp.modules.pvp;

import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.SliderSetting;

public class NoHurtCamModule extends Module {
	public final SliderSetting strength = slider("Shake Strength", 0, 0, 100, 5, "%");

	public NoHurtCamModule() { super("No Hurt Cam", "Removes or reduces the camera shake when hit", Category.PVP, true); }
}
