package net.visualpvp.modules.pvp;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.phys.EntityHitResult;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.setting.ModeSetting;
import net.visualpvp.setting.SliderSetting;
import net.visualpvp.ui.Colors;
import net.visualpvp.ui.Draw;

public class CrosshairModule extends Module {
	private final ModeSetting preset = mode("Preset", "Custom", "Custom", "Classic", "Small", "Precise Dot", "Wide", "T-Shape");
	private final ModeSetting style = mode("Style", "Cross", "Cross", "Cross + Dot", "Dot", "Square", "T-Shape").visibleWhen(this::custom);
	private final SliderSetting size = slider("Size", 5, 1, 15, 1).visibleWhen(this::custom);
	private final SliderSetting gap = slider("Gap", 2, 0, 10, 1).visibleWhen(this::custom);
	private final SliderSetting thickness = slider("Thickness", 1, 1, 4, 1).visibleWhen(this::custom);

	private boolean custom() { return preset.is("Custom"); }

	/** {style, size, gap, thickness} of the active preset (or the custom sliders). */
	private Object[] params() {
		return switch (preset.get()) {
			case "Classic" -> new Object[]{"Cross", 5, 1, 1};
			case "Small" -> new Object[]{"Cross + Dot", 3, 2, 1};
			case "Precise Dot" -> new Object[]{"Dot", 1, 0, 2};
			case "Wide" -> new Object[]{"Cross", 7, 4, 2};
			case "T-Shape" -> new Object[]{"T-Shape", 5, 2, 1};
			default -> new Object[]{style.get(), size.i(), gap.i(), thickness.i()};
		};
	}
	private final ColorSetting color = color("Color", 0xFFFFFFFF);
	private final BoolSetting outline = bool("Outline", true);
	private final BoolSetting targetColor = bool("Color On Target", true);
	private final ColorSetting target = color("Target Color", 0xFFFF5555).visibleWhen(targetColor::on);
	private final BoolSetting thirdPerson = bool("Show In Third Person", false);

	public CrosshairModule() { super("Custom Crosshair", "Your own crosshair style", Category.PVP, false); }

	public void render(GuiGraphics g) {
		if (!mc.options.getCameraType().isFirstPerson() && !thirdPerson.on()) return;
		int cx = g.guiWidth() / 2, cy = g.guiHeight() / 2;
		int col = color.color();
		if (targetColor.on() && mc.hitResult instanceof EntityHitResult ehr) {
			Entity e = ehr.getEntity();
			if (e != null && e.isAlive()) col = target.color();
		}
		Object[] p = params();
		String st = (String) p[0];
		int s = (int) p[1], gp = (int) p[2], t = (int) p[3];
		int half = t / 2;
		switch (st) {
			case "Dot" -> box(g, cx - half, cy - half, t + 1, t + 1, col);
			case "Square" -> {
				box(g, cx - s, cy - s, s * 2 + 1, t, col);
				box(g, cx - s, cy + s - t + 1, s * 2 + 1, t, col);
				box(g, cx - s, cy - s, t, s * 2 + 1, col);
				box(g, cx + s - t + 1, cy - s, t, s * 2 + 1, col);
			}
			default -> {
				boolean tShape = st.equals("T-Shape");
				box(g, cx - gp - s, cy - half, s, t, col);
				box(g, cx + gp + 1, cy - half, s, t, col);
				if (!tShape) box(g, cx - half, cy - gp - s, t, s, col);
				box(g, cx - half, cy + gp + 1, t, s, col);
				if (st.equals("Cross + Dot")) box(g, cx - half, cy - half, t, t, col);
			}
		}
	}

	private void box(GuiGraphics g, int x, int y, int w, int h, int col) {
		if (outline.on()) Draw.rect(g, x - 1, y - 1, w + 2, h + 2, Colors.withAlpha(0x000000, (col >>> 24) * 3 / 4));
		Draw.rect(g, x, y, w, h, col);
	}
}
