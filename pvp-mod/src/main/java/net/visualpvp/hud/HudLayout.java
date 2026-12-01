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
		// [x offset from the screen edge, current y, widest element in this column]
		int[] left = {MARGIN, MARGIN, 0};
		int[] right = {MARGIN, MARGIN, 0};
		for (HudModule h : VisualPvP.modules().hud()) {
			if (!h.isEnabled() || !h.isAuto()) continue;
			if (!editor && !h.shouldRender()) continue;
			int w = h.scaledWidth(), hh = h.scaledHeight();
			int[] col = h.autoColumn == 0 ? left : right;
			if (col[1] > MARGIN && col[1] + hh > sh - MARGIN) {
				// wrap into a new column further towards the centre
				col[0] += col[2] + GAP * 2;
				col[1] = MARGIN;
				col[2] = 0;
			}
			h.autoX = h.autoColumn == 0 ? col[0] : sw - w - col[0];
			h.autoY = col[1];
			col[1] += hh + GAP;
			col[2] = Math.max(col[2], w);
		}
	}
}
