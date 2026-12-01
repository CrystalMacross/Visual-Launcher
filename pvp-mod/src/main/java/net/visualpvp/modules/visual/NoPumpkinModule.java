package net.visualpvp.modules.visual;

import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.BoolSetting;

public class NoPumpkinModule extends Module {
	public final BoolSetting powderSnow = bool("Hide Powder Snow", true);

	public NoPumpkinModule() { super("No Pumpkin Overlay", "Removes the carved pumpkin blur", Category.VISUAL, true); }
}
