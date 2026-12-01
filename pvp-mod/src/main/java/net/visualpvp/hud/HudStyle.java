package net.visualpvp.hud;

import net.minecraft.client.gui.GuiGraphics;
import net.visualpvp.ui.Draw;
import net.visualpvp.ui.Theme;

/** Shared look of in-game HUD elements. */
public final class HudStyle {
	private HudStyle() {}

	public static final int RADIUS = 5;
	public static final int EDGE = 0x14FFFFFF;

	/** Translucent rounded panel with a hairline edge. */
	public static void panel(GuiGraphics g, int x, int y, int w, int h, int bg) {
		if ((bg >>> 24) == 0) return;
		Draw.round(g, x, y, w, h, RADIUS, bg);
		Draw.border(g, x, y, w, h, RADIUS, EDGE);
	}

	/** Small accent indicator at the left edge of a panel. */
	public static void accentMark(GuiGraphics g, int x, int y, int h) {
		Draw.round(g, x, y + (h - 8) / 2, 2, 8, 1, Theme.accent());
	}
}
