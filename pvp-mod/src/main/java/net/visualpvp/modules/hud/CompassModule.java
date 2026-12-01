package net.visualpvp.modules.hud;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.util.Mth;
import net.visualpvp.hud.HudModule;
import net.visualpvp.hud.HudStyle;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.ui.Draw;
import net.visualpvp.ui.Theme;
import net.visualpvp.ui.Type;

/** Horizontal scrolling compass strip. */
public class CompassModule extends HudModule {
	private static final String[] NAMES = {"S", "SW", "W", "NW", "N", "NE", "E", "SE"};
	private final BoolSetting background = bool("Background", false);
	private final ColorSetting bgColor = color("Background Color", Theme.HUD_BG).visibleWhen(background::on);
	private final BoolSetting degrees = bool("Show Degrees", true);

	public CompassModule() { super("Direction HUD", "Compass bar showing where you look", false, 0.40, 0.01); }

	@Override
	public void render(GuiGraphics g, boolean editor) {
		width = 168;
		height = degrees.on() ? 26 : 17;
		float yaw = mc.player != null ? Mth.wrapDegrees(mc.player.getYRot()) : 0f;
		if (background.on()) HudStyle.panel(g, 0, 0, width, height, bgColor.color());
		g.enableScissor(2, 0, width - 2, height);
		float pxPerDeg = 1.4f;
		int center = width / 2;
		for (int deg = -180; deg < 540; deg += 15) {
			float diff = Mth.wrapDegrees(deg - yaw);
			float x = center + diff * pxPerDeg;
			if (x < -10 || x > width + 10) continue;
			float edge = 1f - Math.min(1f, Math.abs(diff * pxPerDeg) / (width / 2f));
			int norm = Math.floorMod(deg, 360);
			if (norm % 45 == 0) {
				String n = NAMES[norm / 45];
				boolean cardinal = n.length() == 1;
				int col = cardinal ? Theme.TEXT : Theme.TEXT_2;
				(cardinal ? Type.LABEL : Type.CAPTION).centered(g, n, x, cardinal ? 5 : 6, net.visualpvp.ui.Colors.fade(col, 0.35f + 0.65f * edge), !background.on());
			} else {
				Draw.rect(g, Math.round(x), 6, 1, 4, net.visualpvp.ui.Colors.withAlpha(0xFFFFFF, Math.round(0x60 * edge)));
			}
		}
		g.disableScissor();
		Draw.round(g, center - 1, 0, 3, 3, 1, Theme.accent());
		if (degrees.on()) {
			float d = (yaw + 180f + 360f) % 360f;
			Type.MONO.centered(g, String.format(java.util.Locale.ROOT, "%.0f°", d), center, 16, Theme.accent(), !background.on());
		}
	}
}
