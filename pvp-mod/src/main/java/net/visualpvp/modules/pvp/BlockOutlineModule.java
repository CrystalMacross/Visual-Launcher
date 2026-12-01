package net.visualpvp.modules.pvp;

import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.setting.SliderSetting;

public class BlockOutlineModule extends Module {
	public final ColorSetting color = color("Outline Color", 0xFFB48CFF);
	public final SliderSetting thickness = slider("Thickness", 3, 1, 10, 0.5);

	public BlockOutlineModule() { super("Block Outline", "Custom color for the block you look at", Category.PVP, false); }
}
