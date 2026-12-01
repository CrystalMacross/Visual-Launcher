package net.visualpvp.modules.visual;

import net.minecraft.client.gui.GuiGraphics;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.setting.SliderSetting;
import net.visualpvp.ui.Colors;
import net.visualpvp.ui.Draw;

/** Coloured glow at the screen edges when you take damage (and optionally at low health). */
public class HurtVignetteModule extends Module {
	private final ColorSetting color = color("Color", 0xFFF2555A);
	private final SliderSetting intensity = slider("Intensity", 60, 10, 100, 5, "%");
	private final SliderSetting size = slider("Size", 25, 10, 50, 5, "%");
	private final BoolSetting lowHealth = bool("Pulse At Low Health", true);
	private final SliderSetting lowAt = slider("Low Health Below", 6, 1, 10, 1, " hearts").visibleWhen(lowHealth::on);

	public HurtVignetteModule() { super("Hurt Vignette", "Colored screen edges when you take damage", Category.VISUAL, false); }

	public void render(GuiGraphics g) {
		if (!isEnabled() || mc.player == null || mc.options.hideGui) return;
		float hurt = mc.player.hurtDuration > 0 ? mc.player.hurtTime / (float) mc.player.hurtDuration : 0f;
		float a = hurt * hurt;
		if (lowHealth.on() && mc.player.getHealth() <= lowAt.f() * 2 && mc.player.isAlive()) {
			float pulse = 0.5f + 0.5f * (float) Math.sin(System.currentTimeMillis() / 300.0);
			a = Math.max(a, 0.35f + 0.25f * pulse);
		}
		if (a <= 0.01f) return;
		int c = Colors.fade(color.color() | 0xFF000000, a * intensity.f() / 100f);
		int w = g.guiWidth(), h = g.guiHeight();
		int t = Math.round(Math.min(w, h) * size.f() / 100f);
		var pose = g.pose();
		Draw.fadeDown(g, 0, 0, w, t, c);
		Draw.fadeRight(g, 0, 0, t, h, c);
		pose.pushMatrix();
		pose.translate(0, h);
		pose.scale(1f, -1f);
		Draw.fadeDown(g, 0, 0, w, t, c);
		pose.popMatrix();
		pose.pushMatrix();
		pose.translate(w, 0);
		pose.scale(-1f, 1f);
		Draw.fadeRight(g, 0, 0, t, h, c);
		pose.popMatrix();
	}
}
