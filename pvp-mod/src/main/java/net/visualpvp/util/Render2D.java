package net.visualpvp.util;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;

/** Small set of 2D helpers on top of GuiGraphics (rounded boxes, gradients, colour maths). */
public final class Render2D {
	private Render2D() {}

	public static Font font() { return Minecraft.getInstance().font; }

	public static void rect(GuiGraphics g, int x, int y, int w, int h, int color) {
		if (w <= 0 || h <= 0 || (color >>> 24) == 0) return;
		g.fill(x, y, x + w, y + h, color);
	}

	/** Filled rectangle with rounded corners (radius in GUI pixels). */
	public static void rounded(GuiGraphics g, int x, int y, int w, int h, int r, int color) {
		if (w <= 0 || h <= 0 || (color >>> 24) == 0) return;
		r = Math.max(0, Math.min(r, Math.min(w, h) / 2));
		if (r == 0) { g.fill(x, y, x + w, y + h, color); return; }
		g.fill(x, y + r, x + w, y + h - r, color);
		for (int i = 0; i < r; i++) {
			double dy = r - i - 0.5;
			int inset = (int) Math.round(r - Math.sqrt(r * r - dy * dy));
			g.fill(x + inset, y + i, x + w - inset, y + i + 1, color);
			g.fill(x + inset, y + h - i - 1, x + w - inset, y + h - i, color);
		}
	}

	/** Rounded outline drawn as ring of 1px. */
	public static void roundedOutline(GuiGraphics g, int x, int y, int w, int h, int r, int color) {
		if (w <= 2 || h <= 2) return;
		r = Math.max(0, Math.min(r, Math.min(w, h) / 2));
		g.fill(x + r, y, x + w - r, y + 1, color);
		g.fill(x + r, y + h - 1, x + w - r, y + h, color);
		g.fill(x, y + r, x + 1, y + h - r, color);
		g.fill(x + w - 1, y + r, x + w, y + h - r, color);
		for (int i = 0; i < r; i++) {
			double dy = r - i - 0.5;
			int inset = (int) Math.round(r - Math.sqrt(r * r - dy * dy));
			double dyn = r - i - 1.5;
			int next = i + 1 < r ? (int) Math.round(r - Math.sqrt(r * r - dyn * dyn)) : 0;
			int len = Math.max(1, inset - next);
			// left/right segments of the arc
			g.fill(x + inset - len + 1, y + i, x + inset + 1, y + i + 1, color);
			g.fill(x + w - inset - 1, y + i, x + w - inset + len - 1, y + i + 1, color);
			g.fill(x + inset - len + 1, y + h - i - 1, x + inset + 1, y + h - i, color);
			g.fill(x + w - inset - 1, y + h - i - 1, x + w - inset + len - 1, y + h - i, color);
		}
	}

	public static void gradientH(GuiGraphics g, int x, int y, int w, int h, int left, int right) {
		for (int i = 0; i < w; i++) {
			g.fill(x + i, y, x + i + 1, y + h, lerpColor(left, right, w <= 1 ? 0 : i / (float) (w - 1)));
		}
	}

	public static void gradientV(GuiGraphics g, int x, int y, int w, int h, int top, int bottom) {
		g.fillGradient(x, y, x + w, y + h, top, bottom);
	}

	public static void text(GuiGraphics g, String s, int x, int y, int color, boolean shadow) {
		g.drawString(font(), s, x, y, opaque(color), shadow);
	}

	public static void centered(GuiGraphics g, String s, int cx, int y, int color, boolean shadow) {
		g.drawString(font(), s, cx - font().width(s) / 2, y, opaque(color), shadow);
	}

	public static int width(String s) { return font().width(s); }

	/** Text colours with alpha 0 are invisible since 1.21.6, so default missing alpha to opaque. */
	public static int opaque(int color) {
		return (color >>> 24) == 0 ? color | 0xFF000000 : color;
	}

	public static int alpha(int color, float mul) {
		int a = Math.round(((color >>> 24) & 0xFF) * Math.max(0f, Math.min(1f, mul)));
		return (a << 24) | (color & 0xFFFFFF);
	}

	public static int withAlpha(int color, int a) {
		return (Math.max(0, Math.min(255, a)) << 24) | (color & 0xFFFFFF);
	}

	public static int lerpColor(int a, int b, float t) {
		t = Math.max(0f, Math.min(1f, t));
		int aa = a >>> 24, ar = (a >> 16) & 0xFF, ag = (a >> 8) & 0xFF, ab = a & 0xFF;
		int ba = b >>> 24, br = (b >> 16) & 0xFF, bg = (b >> 8) & 0xFF, bb = b & 0xFF;
		return ((int) (aa + (ba - aa) * t) << 24) | ((int) (ar + (br - ar) * t) << 16)
			| ((int) (ag + (bg - ag) * t) << 8) | (int) (ab + (bb - ab) * t);
	}

	public static boolean hover(double mx, double my, int x, int y, int w, int h) {
		return mx >= x && mx < x + w && my >= y && my < y + h;
	}

	/** Frame-rate independent exponential smoothing. */
	public static float approach(float current, float target, float speed, float deltaSeconds) {
		float k = 1f - (float) Math.exp(-speed * deltaSeconds);
		float v = current + (target - current) * k;
		return Math.abs(v - target) < 0.001f ? target : v;
	}
}
