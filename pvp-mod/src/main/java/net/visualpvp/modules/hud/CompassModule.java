package net.visualpvp.modules.hud;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.util.Mth;
import net.visualpvp.VisualPvP;
import net.visualpvp.hud.HudModule;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.util.Render2D;

/** Horizontal scrolling compass strip. */
public class CompassModule extends HudModule {
	private static final String[] NAMES = {"S", "SW", "W", "NW", "N", "NE", "E", "SE"};
	private final BoolSetting background = bool("Background", true);
	private final ColorSetting bgColor = color("Background Color", 0x90101018).visibleWhen(background::on);
	private final BoolSetting degrees = bool("Show Degrees", true);

	public CompassModule() { super("Direction HUD", "Compass bar showing where you look", false, 0.40, 0.01); }

	@Override
	public void render(GuiGraphics g, boolean editor) {
		width = 160;
		height = degrees.on() ? 24 : 16;
		float yaw = mc.player != null ? Mth.wrapDegrees(mc.player.getYRot()) : 0f;
		if (background.on()) Render2D.rounded(g, 0, 0, width, height, 4, bgColor.color());
		g.enableScissor(0, 0, width, height);
		float pxPerDeg = 1.4f;
		int center = width / 2;
		for (int deg = -180; deg < 540; deg += 15) {
			float diff = Mth.wrapDegrees(deg - yaw);
			int x = Math.round(center + diff * pxPerDeg);
			if (x < -10 || x > width + 10) continue;
			int norm = Math.floorMod(deg, 360);
			if (norm % 45 == 0) {
				String n = NAMES[norm / 45];
				boolean cardinal = n.length() == 1;
				Render2D.centered(g, n, x, 4, cardinal ? 0xFFFFFFFF : 0xFFA0A0B0, true);
			} else {
				Render2D.rect(g, x, 6, 1, 4, 0x80FFFFFF);
			}
		}
		g.disableScissor();
		Render2D.rect(g, center, 0, 1, 3, VisualPvP.accent());
		if (degrees.on()) {
			float d = (yaw + 180f + 360f) % 360f;
			Render2D.centered(g, String.format(java.util.Locale.ROOT, "%.0f°", d), center, 14, VisualPvP.accent(), true);
		}
	}
}
