package net.visualpvp.modules.utility;

import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;

public class ThemeModule extends Module {
	public final ColorSetting accent = color("Accent", 0xFF8B5CF6);
	public final ColorSetting accent2 = color("Accent 2", 0xFF3B82F6);
	public final BoolSetting blur = bool("Blur Menu Background", true);
	public final net.visualpvp.setting.SliderSetting opacity = slider("Menu Opacity", 100, 20, 100, 5, "%");
	public final BoolSetting animations = bool("Animations", true);

	public ThemeModule() { super("Client Theme", "Accent colors and menu style", Category.UTILITY, true); }

	@Override
	public void setEnabled(boolean on) { super.setEnabled(true); }
}
