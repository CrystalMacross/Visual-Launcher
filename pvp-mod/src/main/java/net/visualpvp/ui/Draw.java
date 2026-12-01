package net.visualpvp.ui;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.resources.Identifier;

/**
 * Drawing primitives. Rounded shapes, shadows and gradients are anti-aliased nine-slice
 * sprites (4x resolution) tinted at draw time, so they stay smooth at every GUI scale.
 */
public final class Draw {
	private Draw() {}

	private static final int[] RADII = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 20, 24};
	private static final Identifier[] FILL = new Identifier[RADII.length];
	private static final Identifier[] HAIRLINE = new Identifier[RADII.length];
	private static final Identifier[] STROKE = new Identifier[RADII.length];
	private static final Identifier SHADOW_SM = id("shadow/shadow_sm"), SHADOW_LG = id("shadow/shadow_lg");
	private static final Identifier FADE_H = id("fx/fade_h"), FADE_V = id("fx/fade_v"), GLOW = id("fx/glow");
	private static final Identifier MARK = id("brand/mark");
	private static final Identifier HUE = id("fx/hue"), CHECKER = id("fx/checker"), DOTS = id("fx/dots");

	static {
		for (int i = 0; i < RADII.length; i++) {
			FILL[i] = id("round/r" + RADII[i]);
			HAIRLINE[i] = id("round/o" + RADII[i]);
			STROKE[i] = id("round/b" + RADII[i]);
		}
	}

	private static Identifier id(String path) { return Identifier.fromNamespaceAndPath("visualpvp", path); }

	private static int radiusIndex(int r, int w, int h) {
		r = Math.min(r, Math.min(w, h) / 2);
		int idx = -1;
		for (int i = 0; i < RADII.length; i++) if (RADII[i] <= r) idx = i;
		return idx;
	}

	private static void sprite(GuiGraphics g, Identifier id, int x, int y, int w, int h, int color) {
		if (w <= 0 || h <= 0 || (color >>> 24) == 0) return;
		g.blitSprite(RenderPipelines.GUI_TEXTURED, id, x, y, w, h, color);
	}

	public static void rect(GuiGraphics g, int x, int y, int w, int h, int color) {
		if (w <= 0 || h <= 0 || (color >>> 24) == 0) return;
		g.fill(x, y, x + w, y + h, color);
	}

	/** Filled rounded rectangle. */
	public static void round(GuiGraphics g, int x, int y, int w, int h, int r, int color) {
		int i = radiusIndex(r, w, h);
		if (i < 0) rect(g, x, y, w, h, color);
		else sprite(g, FILL[i], x, y, w, h, color);
	}

	/** Half-pixel hairline border (one physical pixel at GUI scale 2). */
	public static void border(GuiGraphics g, int x, int y, int w, int h, int r, int color) {
		int i = radiusIndex(Math.max(r, 1), w, h);
		if (i >= 0) sprite(g, HAIRLINE[i], x, y, w, h, color);
	}

	/** One GUI pixel border, used for focus rings and selections. */
	public static void stroke(GuiGraphics g, int x, int y, int w, int h, int r, int color) {
		int i = radiusIndex(Math.max(r, 1), w, h);
		if (i >= 0) sprite(g, STROKE[i], x, y, w, h, color);
	}

	/** Card: fill + hairline border. */
	public static void card(GuiGraphics g, int x, int y, int w, int h, int r, int fill, int border) {
		round(g, x, y, w, h, r, fill);
		border(g, x, y, w, h, r, border);
	}

	public static void circle(GuiGraphics g, float cx, float cy, float radius, int color) {
		int d = Math.max(2, Math.round(radius * 2));
		round(g, Math.round(cx - d / 2f), Math.round(cy - d / 2f), d, d, d / 2, color);
	}

	/** Soft drop shadow around the rectangle. {@code large} for floating windows. */
	public static void shadow(GuiGraphics g, int x, int y, int w, int h, boolean large, float strength) {
		int pad = large ? 24 : 8;
		int a = Math.round(255 * Math.max(0f, Math.min(1f, strength)));
		sprite(g, large ? SHADOW_LG : SHADOW_SM, x - pad, y - pad + (large ? 6 : 2), w + pad * 2, h + pad * 2, a << 24);
	}

	/** Horizontal gradient between two colours. */
	public static void gradientH(GuiGraphics g, int x, int y, int w, int h, int left, int right) {
		rect(g, x, y, w, h, right);
		sprite(g, FADE_H, x, y, w, h, left);
	}

	/** Colour fading out to transparent towards the right. */
	public static void fadeRight(GuiGraphics g, int x, int y, int w, int h, int color) {
		sprite(g, FADE_H, x, y, w, h, color);
	}

	/** Colour fading out to transparent towards the bottom. */
	public static void fadeDown(GuiGraphics g, int x, int y, int w, int h, int color) {
		sprite(g, FADE_V, x, y, w, h, color);
	}

	public static void gradientV(GuiGraphics g, int x, int y, int w, int h, int top, int bottom) {
		g.fillGradient(x, y, x + w, y + h, top, bottom);
	}

	/** Radial glow centred on (cx, cy). */
	public static void glow(GuiGraphics g, int cx, int cy, int radius, int color) {
		sprite(g, GLOW, cx - radius, cy - radius, radius * 2, radius * 2, color);
	}

	/** The "34" brand mark (white, tinted with {@code color}). */
	public static void mark(GuiGraphics g, int x, int y, int size, int color) { sprite(g, MARK, x, y, size, size, color); }

	public static void hue(GuiGraphics g, int x, int y, int w, int h) { sprite(g, HUE, x, y, w, h, 0xFFFFFFFF); }

	public static void checker(GuiGraphics g, int x, int y, int w, int h) { sprite(g, CHECKER, x, y, w, h, 0xFFFFFFFF); }

	public static void dots(GuiGraphics g, int x, int y, int w, int h, int color) { sprite(g, DOTS, x, y, w, h, color); }

	public static void hline(GuiGraphics g, int x, int y, int w, int color) { rect(g, x, y, w, 1, color); }

	public static void vline(GuiGraphics g, int x, int y, int h, int color) { rect(g, x, y, 1, h, color); }

	public static boolean inside(double mx, double my, int x, int y, int w, int h) {
		return mx >= x && mx < x + w && my >= y && my < y + h;
	}

	/** Frame-rate independent exponential smoothing. */
	public static float approach(float current, float target, float speed, float dt) {
		float k = 1f - (float) Math.exp(-speed * dt);
		float v = current + (target - current) * k;
		return Math.abs(v - target) < 0.002f ? target : v;
	}
}
