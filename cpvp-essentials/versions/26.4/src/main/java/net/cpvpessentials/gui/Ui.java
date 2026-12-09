package net.cpvpessentials.gui;

import org.joml.Matrix3x2fStack;

import net.cpvpessentials.CpvpEssentials;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.GuiPipeline;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.Identifier;
import net.minecraft.util.FormattedCharSequence;

/**
 * Drawing helpers for the menu. Rounded corners, circles and soft shadows come from small anti aliased
 * textures with linear filtering, so they stay smooth on every GUI scale.
 */
final class Ui {
	static final Identifier ROUND = CpvpEssentials.id("textures/gui/round.png");
	static final Identifier ROUND_OUTLINE = CpvpEssentials.id("textures/gui/round_outline.png");
	static final Identifier CIRCLE = CpvpEssentials.id("textures/gui/circle.png");
	static final Identifier SHADOW = CpvpEssentials.id("textures/gui/shadow.png");
	static final Identifier GLOW = CpvpEssentials.id("textures/gui/glow.png");

	// Palette (ARGB). Accent colours are taken from the end crystal: pink core, violet glass, a hint of cyan.
	static final int ACCENT = 0xFFE24BFF;
	static final int ACCENT_2 = 0xFF7C5CFF;
	static final int ACCENT_3 = 0xFF39D5FF;
	static final int TEXT = 0xFFF5F2FF;
	static final int TEXT_2 = 0xFFB4AECB;
	static final int TEXT_3 = 0xFF7D7792;

	private Ui() {
	}

	// ---- colours ----------------------------------------------------------------------------------

	static int alpha(int color) {
		return color >>> 24;
	}

	/** Multiplies the alpha of {@code color} by {@code factor}. */
	static int fade(int color, float factor) {
		int a = Math.round(alpha(color) * Math.max(0f, Math.min(1f, factor)));
		return (a << 24) | (color & 0xFFFFFF);
	}

	static int withAlpha(int rgb, int alpha) {
		return (Math.max(0, Math.min(255, alpha)) << 24) | (rgb & 0xFFFFFF);
	}

	static int lerp(int a, int b, float t) {
		t = Math.max(0f, Math.min(1f, t));
		int aa = a >>> 24, ar = a >> 16 & 0xFF, ag = a >> 8 & 0xFF, ab = a & 0xFF;
		int ba = b >>> 24, br = b >> 16 & 0xFF, bg = b >> 8 & 0xFF, bb = b & 0xFF;
		return Math.round(aa + (ba - aa) * t) << 24 | Math.round(ar + (br - ar) * t) << 16
				| Math.round(ag + (bg - ag) * t) << 8 | Math.round(ab + (bb - ab) * t);
	}

	// ---- shapes -----------------------------------------------------------------------------------

	private static void tex(GuiGraphicsExtractor g, Identifier texture, int x, int y, int w, int h, int u, int v, int uw, int vh,
			int size, int color) {
		if (w <= 0 || h <= 0) {
			return;
		}
		g.blit(GuiPipeline.TEXTURED, texture, x, y, (float) u, (float) v, w, h, uw, vh, size, size, color);
	}

	static void rect(GuiGraphicsExtractor g, int x, int y, int w, int h, int color) {
		if (w > 0 && h > 0 && alpha(color) > 0) {
			g.fill(x, y, x + w, y + h, color);
		}
	}

	/** Filled rectangle with smooth rounded corners. */
	static void round(GuiGraphicsExtractor g, int x, int y, int w, int h, int radius, int color) {
		if (w <= 0 || h <= 0 || alpha(color) == 0) {
			return;
		}
		int r = Math.min(radius, Math.min(w, h) / 2);
		if (r <= 0) {
			g.fill(x, y, x + w, y + h, color);
			return;
		}
		tex(g, ROUND, x, y, r, r, 0, 0, 16, 16, 64, color);
		tex(g, ROUND, x + w - r, y, r, r, 48, 0, 16, 16, 64, color);
		tex(g, ROUND, x, y + h - r, r, r, 0, 48, 16, 16, 64, color);
		tex(g, ROUND, x + w - r, y + h - r, r, r, 48, 48, 16, 16, 64, color);
		rect(g, x + r, y, w - 2 * r, r, color);
		rect(g, x, y + r, w, h - 2 * r, color);
		rect(g, x + r, y + h - r, w - 2 * r, r, color);
	}

	/** Thin rounded border (about 1 px at radius 8). */
	static void outline(GuiGraphicsExtractor g, int x, int y, int w, int h, int radius, int color) {
		if (w <= 0 || h <= 0 || alpha(color) == 0) {
			return;
		}
		int r = Math.max(1, Math.min(radius, Math.min(w, h) / 2));
		tex(g, ROUND_OUTLINE, x, y, r, r, 0, 0, 16, 16, 64, color);
		tex(g, ROUND_OUTLINE, x + w - r, y, r, r, 48, 0, 16, 16, 64, color);
		tex(g, ROUND_OUTLINE, x, y + h - r, r, r, 0, 48, 16, 16, 64, color);
		tex(g, ROUND_OUTLINE, x + w - r, y + h - r, r, r, 48, 48, 16, 16, 64, color);
		tex(g, ROUND_OUTLINE, x + r, y, w - 2 * r, r, 16, 0, 32, 16, 64, color);
		tex(g, ROUND_OUTLINE, x + r, y + h - r, w - 2 * r, r, 16, 48, 32, 16, 64, color);
		tex(g, ROUND_OUTLINE, x, y + r, r, h - 2 * r, 0, 16, 16, 32, 64, color);
		tex(g, ROUND_OUTLINE, x + w - r, y + r, r, h - 2 * r, 48, 16, 16, 32, 64, color);
	}

	/** Soft drop shadow around a box; {@code spread} is how far it reaches out. */
	static void shadow(GuiGraphicsExtractor g, int x, int y, int w, int h, int spread, int color) {
		int s = spread;
		int x0 = x - s, y0 = y - s, x1 = x + w + s, y1 = y + h + s;
		int c = 2 * s; // corner piece size on screen (covers 32 texels of falloff + 32 texels of body edge)
		tex(g, SHADOW, x0, y0, c, c, 0, 0, 64, 64, 128, color);
		tex(g, SHADOW, x1 - c, y0, c, c, 64, 0, 64, 64, 128, color);
		tex(g, SHADOW, x0, y1 - c, c, c, 0, 64, 64, 64, 128, color);
		tex(g, SHADOW, x1 - c, y1 - c, c, c, 64, 64, 64, 64, 128, color);
		tex(g, SHADOW, x0 + c, y0, (x1 - x0) - 2 * c, c, 60, 0, 8, 64, 128, color);
		tex(g, SHADOW, x0 + c, y1 - c, (x1 - x0) - 2 * c, c, 60, 64, 8, 64, 128, color);
		tex(g, SHADOW, x0, y0 + c, c, (y1 - y0) - 2 * c, 0, 60, 64, 8, 128, color);
		tex(g, SHADOW, x1 - c, y0 + c, c, (y1 - y0) - 2 * c, 64, 60, 64, 8, 128, color);
		rect(g, x0 + c, y0 + c, (x1 - x0) - 2 * c, (y1 - y0) - 2 * c, color);
	}

	static void circle(GuiGraphicsExtractor g, int x, int y, int size, int color) {
		if (alpha(color) > 0) {
			tex(g, CIRCLE, x, y, size, size, 0, 0, 64, 64, 64, color);
		}
	}

	/** Soft radial glow centred on (cx, cy). */
	static void glow(GuiGraphicsExtractor g, int cx, int cy, int size, int color) {
		if (alpha(color) > 0) {
			tex(g, GLOW, cx - size / 2, cy - size / 2, size, size, 0, 0, 128, 128, 128, color);
		}
	}

	/** Left-to-right gradient (vanilla only has top-to-bottom, so it is drawn rotated). */
	static void gradientH(GuiGraphicsExtractor g, int x0, int y0, int x1, int y1, int left, int right) {
		if (x1 <= x0 || y1 <= y0) {
			return;
		}
		Matrix3x2fStack pose = g.pose();
		pose.pushMatrix();
		pose.translate(x0, y1);
		pose.rotate((float) (-Math.PI / 2));
		g.fillGradient(0, 0, y1 - y0, x1 - x0, left, right);
		pose.popMatrix();
	}

	/** Pill shape (fully rounded ends) with a left-to-right colour gradient. Height should be even. */
	static void pill(GuiGraphicsExtractor g, int x, int y, int w, int h, int left, int right) {
		int r = h / 2;
		if (w < h) {
			w = h;
		}
		tex(g, CIRCLE, x, y, r, h, 0, 0, 32, 64, 64, left);
		tex(g, CIRCLE, x + w - r, y, r, h, 32, 0, 32, 64, 64, right);
		if (w > 2 * r) {
			// the caps carry the end colours, so the middle runs exactly from one to the other (no visible step)
			gradientH(g, x + r, y, x + w - r, y + h, left, right);
		}
	}

	// ---- text -------------------------------------------------------------------------------------

	static void text(GuiGraphicsExtractor g, Font font, Component text, int x, int y, int color) {
		if (alpha(color) > 3) {
			g.text(font, text, x, y, color, false);
		}
	}

	static void text(GuiGraphicsExtractor g, Font font, String text, int x, int y, int color) {
		if (alpha(color) > 3) {
			g.text(font, text, x, y, color, false);
		}
	}

	static void textShadow(GuiGraphicsExtractor g, Font font, Component text, int x, int y, int color) {
		if (alpha(color) > 3) {
			g.text(font, text, x, y, color, true);
		}
	}

	static void textCentered(GuiGraphicsExtractor g, Font font, Component text, int cx, int y, int color) {
		text(g, font, text, cx - font.width(text) / 2, y, color);
	}

	static void textRight(GuiGraphicsExtractor g, Font font, String text, int right, int y, int color) {
		text(g, font, text, right - font.width(text), y, color);
	}

	/** Draws {@code text} with a colour gradient over its width. Returns the width. */
	static int gradientText(GuiGraphicsExtractor g, Font font, String text, int x, int y, int from, int to, boolean bold, boolean shadow) {
		int total = width(font, text, bold);
		int cx = x;
		for (int i = 0; i < text.length();) {
			int cp = text.codePointAt(i);
			String ch = new String(Character.toChars(cp));
			Component part = bold ? Component.literal(ch).withStyle(s -> s.withBold(true)) : Component.literal(ch);
			int w = font.width(part);
			float t = total <= 0 ? 0f : (cx - x + w / 2f) / total;
			if (alpha(from) > 3) {
				g.text(font, part, cx, y, lerp(from, to, t), shadow);
			}
			cx += w;
			i += Character.charCount(cp);
		}
		return total;
	}

	static int width(Font font, String text, boolean bold) {
		return bold ? font.width(Component.literal(text).withStyle(s -> s.withBold(true))) : font.width(text);
	}

	/** Cuts the text with "..." so it fits into {@code maxWidth}. */
	static Component fit(Font font, Component text, int maxWidth) {
		if (font.width(text) <= maxWidth) {
			return text;
		}
		String s = text.getString();
		int end = s.length();
		while (end > 1 && font.width(s.substring(0, end) + "...") > maxWidth) {
			end--;
		}
		return Component.literal(s.substring(0, end).stripTrailing() + "...").withStyle(text.getStyle());
	}

	/** Word-wrapped text; returns the height used. */
	static int wrapped(GuiGraphicsExtractor g, Font font, Component text, int x, int y, int width, int color, int maxLines) {
		int line = 0;
		for (FormattedCharSequence seq : font.split(text, width)) {
			if (line >= maxLines) {
				break;
			}
			if (alpha(color) > 3) {
				g.text(font, seq, x, y + line * 10, color, false);
			}
			line++;
		}
		return line * 10;
	}

	static int wrappedHeight(Font font, Component text, int width, int maxLines) {
		return Math.min(maxLines, font.split(text, width).size()) * 10;
	}
}
