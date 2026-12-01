package net.visualpvp.modules.pvp;

import net.visualpvp.hooks.HurtColorTarget;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.ColorSetting;

public class HitColorModule extends Module {
	public static final int VANILLA = 0xB2FF0000;
	public final ColorSetting color = color("Hit Color", 0x9955AAFF);
	private int applied = VANILLA;

	public HitColorModule() { super("Hit Color", "Change the red flash when entities get hit", Category.PVP, false); }

	@Override
	public void onTick() { apply(color.color()); }

	@Override
	protected void onDisable() { apply(VANILLA); }

	private void apply(int argb) {
		if (argb == applied || mc.gameRenderer == null) return;
		((HurtColorTarget) mc.gameRenderer.overlayTexture()).visualpvp$setHurtColor(argb);
		applied = argb;
	}
}
