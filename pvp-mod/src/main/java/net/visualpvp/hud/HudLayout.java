package net.visualpvp.hud;

import net.visualpvp.VisualPvP;

/**
 * Stacks elements that the user has not placed yet into a left and a right column,
 * so the default layout never overlaps, whatever the window size.
 */
public final class HudLayout {
	private static final int MARGIN = 3, GAP = 2;

	private HudLayout() {}

	public static void apply(int sw, int sh, boolean editor) {
		// top-centre slot first, so wrapped side columns can start below it
		int topBand = MARGIN;
		for (HudModule h : VisualPvP.modules().hud()) {
			if (h.autoColumn != 2 || !h.isEnabled() || !h.isAuto() || (!editor && !h.shouldRender())) continue;
			h.autoX = (sw - h.scaledWidth()) / 2;
			h.autoY = topBand;
			topBand += h.scaledHeight() + GAP;
		}
		// [x offset from the screen edge, current y, widest element in this column]
		int[] left = {MARGIN, MARGIN, 0};
		int[] right = {MARGIN, MARGIN, 0};
		for (HudModule h : VisualPvP.modules().hud()) {
			if (!h.isEnabled() || !h.isAuto() || h.autoColumn == 2) continue;
			if (!editor && !h.shouldRender()) continue;
			int[] anchored = h.anchoredPosition(sw, sh);
			if (anchored != null) {
				h.autoX = anchored[0];
				h.autoY = anchored[1];
				continue;
			}
			int w = h.scaledWidth(), hh = h.scaledHeight();
			int[] col = h.autoColumn == 0 ? left : right;
			if (col[1] > MARGIN && col[1] + hh > sh - MARGIN) {
				// wrap into a new column further towards the centre, below the top-centre slot
				col[0] += col[2] + GAP * 2;
				col[1] = topBand;
				col[2] = 0;
			}
			h.autoX = h.autoColumn == 0 ? col[0] : sw - w - col[0];
			h.autoY = col[1];
			col[1] += hh + GAP;
			col[2] = Math.max(col[2], w);
		}
	}
}
