package net.visualpvp.ui;

import com.mojang.blaze3d.platform.cursor.CursorTypes;
import net.minecraft.client.gui.GuiGraphics;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.setting.SliderSetting;
import org.jspecify.annotations.Nullable;

import java.awt.Color;
import java.util.List;
import java.util.Locale;
import java.util.function.Consumer;

/** Reusable controls. Every widget draws itself and registers its interaction in one call. */
public final class Widgets {
	private Widgets() {}

	public enum Variant { PRIMARY, SECONDARY, GHOST, DANGER }

	/** Animation key scoped to a widget id. */
	private record Key(Object id, String part) {}

	public static final int TOGGLE_W = 24, TOGGLE_H = 13;
	public static final int[] PRESETS = {0xFFFFFFFF, 0xFFF2555A, 0xFFF5A524, 0xFFF5D547, 0xFF3DD68C,
		0xFF2CC8D6, 0xFF4C8DF6, 0xFF7C6CF6, 0xFFC65CF2, 0xFFF25CA8};

	// ------------------------------------------------------------------ buttons

	public static void button(Ui ui, Object id, int x, int y, int w, int h, @Nullable Icon icon, String label, Variant v, Runnable action) {
		GuiGraphics g = ui.g;
		boolean hov = ui.clickable(id, x, y, w, h, (b, px, py) -> { if (b == 0) action.run(); });
		boolean down = ui.active(id) && hov;
		float t = ui.anim.of(new Key(id, "hover"), hov, 22f);
		int r = Math.min(Theme.R_MD, h / 2);
		int fg;
		switch (v) {
			case PRIMARY -> {
				int bg = Colors.shade(Theme.accent(), down ? -0.12f : 0.10f * t);
				Draw.shadow(g, x, y, w, h, false, 0.35f);
				Draw.round(g, x, y, w, h, r, bg);
				Draw.round(g, x + 1, y, w - 2, Math.max(2, h / 2), r, 0x14FFFFFF);
				Draw.border(g, x, y, w, h, r, 0x2EFFFFFF);
				fg = Theme.onAccent();
			}
			case SECONDARY -> {
				int bg = down ? Theme.SURFACE_ACTIVE : Colors.lerp(Theme.SURFACE, Theme.SURFACE_HOVER, t);
				Draw.card(g, x, y, w, h, r, bg, Colors.lerp(Theme.BORDER, Theme.BORDER_STRONG, t));
				fg = Theme.TEXT;
			}
			case DANGER -> {
				Draw.round(g, x, y, w, h, r, Colors.fade(Theme.DANGER, (down ? 0.22f : 0.12f) * t));
				fg = Colors.lerp(Theme.TEXT_2, Theme.DANGER, t);
			}
			default -> {
				Draw.round(g, x, y, w, h, r, Colors.withAlpha(0xFFFFFF, Math.round((down ? 22 : 13) * t)));
				fg = Colors.lerp(Theme.TEXT_2, Theme.TEXT, t);
			}
		}
		int iconSize = h >= 24 ? 12 : 10;
		if (label.isEmpty()) {
			if (icon != null) icon.center(g, x, y, w, h, iconSize, fg);
			return;
		}
		float lw = Type.LABEL.width(label);
		float cw = lw + (icon != null ? iconSize + 6 : 0);
		float cx = x + (w - cw) / 2f;
		if (icon != null) {
			icon.draw(g, cx, y + (h - iconSize) / 2f, iconSize, fg);
			cx += iconSize + 6;
		}
		Type.LABEL.middle(g, label, cx, y, h, fg);
	}

	public static void iconButton(Ui ui, Object id, int x, int y, int size, Icon icon, Runnable action) {
		button(ui, id, x, y, size, size, icon, "", Variant.GHOST, action);
	}

	// ------------------------------------------------------------------ toggle

	public static void toggle(Ui ui, Object id, int x, int y, boolean on, Runnable onToggle) {
		GuiGraphics g = ui.g;
		boolean hov = ui.clickable(id, x - 2, y - 2, TOGGLE_W + 4, TOGGLE_H + 4, (b, px, py) -> { if (b == 0) onToggle.run(); });
		float t = ui.anim.of(new Key(id, "on"), on, 16f);
		float h = ui.anim.of(new Key(id, "hover"), hov, 20f);
		boolean down = ui.active(id) && hov;
		int off = Colors.lerp(0xFF26272F, 0xFF2E2F38, h);
		int track = Colors.lerp(off, Colors.shade(Theme.accent(), 0.06f * h), t);
		Draw.round(g, x, y, TOGGLE_W, TOGGLE_H, TOGGLE_H / 2, track);
		Draw.border(g, x, y, TOGGLE_W, TOGGLE_H, TOGGLE_H / 2, Colors.lerp(0x1AFFFFFF, 0x26FFFFFF, t));
		int kh = TOGGLE_H - 4;
		int kw = down ? kh + 2 : kh;
		float kx = x + 2 + (TOGGLE_W - 4 - kw) * t;
		Draw.shadow(g, Math.round(kx), y + 2, kw, kh, false, 0.35f);
		Draw.round(g, Math.round(kx), y + 2, kw, kh, kh / 2, 0xFFFFFFFF);
	}

	// ------------------------------------------------------------------ slider

	public static void slider(Ui ui, SliderSetting s, int x, int y, int w) {
		GuiGraphics g = ui.g;
		int h = 14;
		boolean hov = ui.draggable(s, x - 4, y, w + 8, h, CursorTypes.POINTING_HAND,
			(px, py) -> s.set(s.min + (s.max - s.min) * Math.max(0, Math.min(1, (px - x) / w))));
		boolean drag = ui.active(s);
		float f = (float) ((s.get() - s.min) / (s.max - s.min));
		float shown = ui.anim.to(new Key(s, "value"), f, drag ? 40f : 20f);
		float ht = ui.anim.of(new Key(s, "hover"), hov || drag, 20f);
		int ty = y + h / 2 - 2;
		Draw.round(g, x, ty, w, 4, 2, 0xFF26272F);
		int fw = Math.max(4, Math.round(w * shown));
		Draw.round(g, x, ty, fw, 4, 2, Theme.accent());
		float kx = x + w * shown;
		if (ht > 0.01f) Draw.circle(g, kx, y + h / 2f, 6.5f + ht, Theme.accent(Math.round(0x40 * ht)));
		Draw.circle(g, kx + 0.5f, y + h / 2f + 1f, 5f, 0x40000000);
		Draw.circle(g, kx, y + h / 2f, drag ? 5.5f : 4.5f, 0xFFFFFFFF);
	}

	// ------------------------------------------------------------------ segmented control

	public static void segmented(Ui ui, Object id, int x, int y, int w, int h, List<String> options, String selected, Consumer<String> onSelect) {
		GuiGraphics g = ui.g;
		Draw.card(g, x, y, w, h, Theme.R_MD, Theme.FIELD, Theme.BORDER);
		int n = options.size();
		float seg = (w - 4) / (float) n;
		int sel = Math.max(0, options.indexOf(selected));
		float px = ui.anim.to(new Key(id, "pill"), sel, 18f);
		int pillX = Math.round(x + 2 + px * seg);
		Draw.shadow(g, pillX, y + 2, Math.round(seg), h - 4, false, 0.4f);
		Draw.card(g, pillX, y + 2, Math.round(seg), h - 4, Theme.R_SM, Theme.SURFACE_ACTIVE, Theme.BORDER_STRONG);
		for (int i = 0; i < n; i++) {
			int sx = Math.round(x + 2 + i * seg);
			String opt = options.get(i);
			boolean hov = ui.clickable(new Key(id, opt), sx, y, Math.round(seg), h, (b, mx, my) -> onSelect.accept(opt));
			int col = i == sel ? Theme.TEXT : hov ? Theme.TEXT_2 : Theme.TEXT_3;
			String label = Type.LABEL.ellipsize(opt, seg - 6);
			Type.LABEL.middle(g, label, sx + (seg - Type.LABEL.width(label)) / 2f, y, h, col);
		}
	}

	// ------------------------------------------------------------------ select + popover

	/** Closed dropdown field. */
	public static void select(Ui ui, Object id, int x, int y, int w, int h, String value, boolean open, Runnable toggle) {
		GuiGraphics g = ui.g;
		boolean hov = ui.clickable(id, x, y, w, h, (b, px, py) -> toggle.run());
		float t = ui.anim.of(new Key(id, "hover"), hov || open, 20f);
		Draw.card(g, x, y, w, h, Theme.R_MD, Colors.lerp(Theme.FIELD, Theme.SURFACE_HOVER, t * 0.6f),
			open ? Theme.accent(0xB0) : Colors.lerp(Theme.BORDER, Theme.BORDER_STRONG, t));
		Type.LABEL.middle(g, Type.LABEL.ellipsize(value, w - 26), x + 8, y, h, Theme.TEXT);
		(open ? Icon.CHEVRON_UP : Icon.CHEVRON_DOWN).draw(g, x + w - 16, y + (h - 10) / 2f, 10, Theme.TEXT_3);
	}

	/** Floating option list below (or above) an anchor. */
	public static void popover(Ui ui, Object id, int x, int y, int w, List<String> options, String selected, Consumer<String> pick, Runnable close) {
		int itemH = 20, pad = 4;
		int h = options.size() * itemH + pad * 2;
		int sh = ui.g.guiHeight();
		int py = y + h > sh - 4 ? Math.max(4, y - h - 26) : y;
		ui.overlay(new int[]{x, py, w, h}, () -> {
			GuiGraphics g = ui.g;
			float t = ui.anim.to(new Key(id, "open"), 1f, 22f);
			int oy = py + Math.round((1 - t) * -4);
			Draw.shadow(g, x, oy, w, h, true, 0.55f * t);
			Draw.card(g, x, oy, w, h, Theme.R_LG, Colors.fade(Theme.OVERLAY, t), Colors.fade(Theme.BORDER_STRONG, t));
			for (int i = 0; i < options.size(); i++) {
				String opt = options.get(i);
				int iy = oy + pad + i * itemH;
				boolean hov = ui.clickable(new Key(id, opt), x + pad, iy, w - pad * 2, itemH, (b, mx, my) -> { pick.accept(opt); close.run(); });
				if (hov) Draw.round(g, x + pad, iy, w - pad * 2, itemH, Theme.R_SM, 0x0FFFFFFF);
				boolean sel = opt.equals(selected);
				Type.BODY.middle(g, Type.BODY.ellipsize(opt, w - 34), x + pad + 8, iy, itemH, Colors.fade(sel || hov ? Theme.TEXT : Theme.TEXT_2, t));
				if (sel) Icon.CHECK.draw(g, x + w - pad - 16, iy + (itemH - 10) / 2f, 10, Colors.fade(Theme.accent(), t));
			}
		}, close);
	}

	// ------------------------------------------------------------------ text field

	public static void textField(Ui ui, TextField f, int x, int y, int w, int h, @Nullable Icon icon, String placeholder, @Nullable String shortcut) {
		GuiGraphics g = ui.g;
		boolean focused = ui.focused(f);
		boolean hov = ui.input(f, x, y, w, h);
		float ft = ui.anim.of(new Key(f, "focus"), focused, 20f);
		float ht = ui.anim.of(new Key(f, "hover"), hov, 20f);
		if (ft > 0.01f) Draw.stroke(g, x - 2, y - 2, w + 4, h + 4, Theme.R_MD + 2, Theme.accent(Math.round(0x38 * ft)));
		Draw.round(g, x, y, w, h, Theme.R_MD, Colors.lerp(Theme.FIELD, 0xFF121318, Math.max(ft, ht * 0.5f)));
		Draw.border(g, x, y, w, h, Theme.R_MD, Colors.lerp(Colors.lerp(Theme.BORDER, Theme.BORDER_STRONG, ht), Theme.accent(0xC0), ft));
		int tx = x + 8;
		if (icon != null) {
			icon.draw(g, x + 7, y + (h - 10) / 2f, 10, Colors.lerp(Theme.TEXT_3, Theme.TEXT_2, ft));
			tx = x + 22;
		}
		int right = x + w - 6;
		if (!f.text.isEmpty()) {
			int cs = 14;
			boolean ch = ui.clickable(new Key(f, "clear"), right - cs, y + (h - cs) / 2, cs, cs, (b, mx, my) -> f.set(""));
			Icon.X.center(g, right - cs, y + (h - cs) / 2f, cs, cs, 8, ch ? Theme.TEXT : Theme.TEXT_3);
			right -= cs + 2;
		} else if (shortcut != null && !focused) {
			float kw = kbd(g, 0, 0, shortcut, true);
			kbd(g, right - kw, y + (h - 11) / 2f, shortcut, false);
			right -= Math.round(kw) + 4;
		}
		float avail = right - tx;
		if (f.text.isEmpty()) {
			Type.BODY.middle(g, Type.BODY.ellipsize(placeholder, avail), tx, y, h, Theme.TEXT_3);
		} else {
			String shown = f.text;
			while (shown.length() > 1 && Type.BODY.width(shown) > avail - 2) shown = shown.substring(1);
			Type.BODY.middle(g, shown, tx, y, h, Theme.TEXT);
			tx += Math.round(Type.BODY.width(shown));
		}
		if (focused) {
			boolean solid = System.currentTimeMillis() - f.lastEdit < 500;
			if (solid || (System.currentTimeMillis() / 530) % 2 == 0) {
				Draw.rect(g, f.text.isEmpty() ? tx : tx + 1, y + (h - 9) / 2, 1, 9, Theme.accent());
			}
		}
	}

	// ------------------------------------------------------------------ small display pieces

	/** Keyboard key cap. Returns its width; {@code measure} only measures. */
	public static float kbd(GuiGraphics g, float x, float y, String key, boolean measure) {
		float w = Math.max(11, Type.CAPTION.width(key) + 7);
		if (measure) return w;
		int ix = Math.round(x), iy = Math.round(y);
		Draw.round(g, ix, iy + 1, Math.round(w), 11, Theme.R_XS, 0x40000000);
		Draw.card(g, ix, iy, Math.round(w), 11, Theme.R_XS, Theme.SURFACE_ACTIVE, Theme.BORDER_STRONG);
		Type.CAPTION.middle(g, key, ix + (w - Type.CAPTION.width(key)) / 2f, iy, 11, Theme.TEXT_2);
		return w;
	}

	/** Pill badge. Returns its width. */
	public static int badge(GuiGraphics g, int x, int y, String text, int color) {
		int w = Math.round(Type.CAPTION.width(text)) + 10;
		Draw.round(g, x, y, w, 12, 6, Colors.withAlpha(color, 0x24));
		Type.CAPTION.middle(g, text, x + 5, y, 12, color);
		return w;
	}

	/** Rounded square with an icon, accent tinted when active. */
	public static void iconTile(GuiGraphics g, int x, int y, int size, Icon icon, float active) {
		Draw.round(g, x, y, size, size, Theme.R_MD, Colors.lerp(Theme.SURFACE_ACTIVE, Theme.accent(0x2E), active));
		Draw.border(g, x, y, size, size, Theme.R_MD, Colors.lerp(Theme.BORDER, Theme.accent(0x4A), active));
		int is = size >= 26 ? 12 : 10;
		icon.center(g, x, y, size, size, is, Colors.lerp(Theme.TEXT_2, Theme.accent(), active));
	}

	/** Brand mark: accent tile with a lightning bolt. */
	public static void logo(GuiGraphics g, int x, int y, int size) {
		Draw.shadow(g, x, y, size, size, false, 0.45f);
		Draw.round(g, x, y, size, size, Math.max(4, size / 4), Theme.accent());
		// diagonal accent -> accent 2 blend, soft light from the top, hairline rim, "34" mark
		Draw.round(g, x + size / 3, y + size / 3, size * 2 / 3, size * 2 / 3, Math.max(3, size / 4), Colors.withAlpha(Theme.accent2(), 0x80));
		Draw.fadeDown(g, x + 1, y + 1, size - 2, size / 2, 0x22FFFFFF);
		Draw.border(g, x, y, size, size, Math.max(4, size / 4), 0x30FFFFFF);
		Draw.mark(g, x, y, size, 0xFFFFFFFF);
	}

	public static void sectionLabel(GuiGraphics g, int x, int y, String text) {
		Type.CAPTION.draw(g, text.toUpperCase(Locale.ROOT), x, y, Theme.TEXT_3);
	}

	/** Thin scrollbar that fades in while hovered or scrolling. */
	public static void scrollbar(Ui ui, Object id, int x, int y, int h, float scroll, float content, boolean active) {
		if (content <= h) return;
		float t = ui.anim.of(new Key(id, "bar"), active, 10f);
		if (t < 0.01f) return;
		int bh = Math.max(18, Math.round(h * (h / content)));
		int by = y + Math.round((h - bh) * (scroll / (content - h)));
		Draw.round(ui.g, x, by, 3, bh, 1, Colors.withAlpha(0xFFFFFF, Math.round(0x40 * t)));
	}

	/** Tooltip shown after hovering for a moment. */
	public static void tooltip(Ui ui, Object id, boolean hovered, String text) {
		float t = ui.anim.to(new Key(id, "tip"), hovered ? 1.6f : 0f, hovered ? 2.4f : 30f);
		if (t < 1f) return;
		float a = Math.min(1f, (t - 1f) / 0.3f);
		ui.overlay(() -> {
			GuiGraphics g = ui.g;
			int w = Math.round(Type.CAPTION.width(text)) + 12, h = 16;
			int x = (int) Math.min(ui.mx + 8, g.guiWidth() - w - 4);
			int y = (int) Math.min(ui.my + 12, g.guiHeight() - h - 4);
			Draw.shadow(g, x, y, w, h, false, 0.5f * a);
			Draw.card(g, x, y, w, h, Theme.R_SM, Colors.fade(Theme.OVERLAY, a), Colors.fade(Theme.BORDER_STRONG, a));
			Type.CAPTION.middle(g, text, x + 6, y, h, Colors.fade(Theme.TEXT, a));
		});
	}

	// ------------------------------------------------------------------ colour picker

	public static final int PICKER_H = 118;

	/** Inline colour editor: saturation/brightness, hue, opacity, hex, chroma and presets. */
	public static void colorPicker(Ui ui, ColorSetting c, TextField hex, int x, int y, int w) {
		GuiGraphics g = ui.g;
		float[] hsb = c.hsb();
		int svH = 58;
		// saturation / brightness area
		int pure = 0xFF000000 | (Color.HSBtoRGB(hsb[0], 1f, 1f) & 0xFFFFFF);
		Draw.rect(g, x, y, w, svH, pure);
		Draw.fadeRight(g, x, y, w, svH, 0xFFFFFFFF);
		Draw.gradientV(g, x, y, w, svH, 0x00000000, 0xFF000000);
		Draw.border(g, x, y, w, svH, 1, Theme.BORDER_STRONG);
		ui.draggable(new Key(c, "sv"), x, y, w, svH, CursorTypes.CROSSHAIR, (px, py) -> {
			float s = (float) Math.max(0, Math.min(1, (px - x) / w));
			float b = (float) Math.max(0, Math.min(1, 1 - (py - y) / svH));
			c.setHsb(hsb[0], s, b);
			c.chroma = false;
			hex.set(c.hex());
		});
		float sx = x + hsb[1] * w, sy = y + (1 - hsb[2]) * svH;
		Draw.circle(g, sx, sy, 4.5f, 0xFFFFFFFF);
		Draw.circle(g, sx, sy, 3f, 0xFF000000 | c.get());

		// hue
		int hy = y + svH + 8;
		Draw.round(g, x, hy, w, 6, 3, 0xFF000000);
		Draw.hue(g, x + 1, hy, w - 2, 6);
		ui.draggable(new Key(c, "hue"), x, hy - 3, w, 12, CursorTypes.POINTING_HAND, (px, py) -> {
			float hh = (float) Math.max(0, Math.min(0.999, (px - x) / w));
			c.setHsb(hh, Math.max(hsb[1], 0.05f), Math.max(hsb[2], 0.05f));
			c.chroma = false;
			hex.set(c.hex());
		});
		knob(g, x + hsb[0] * w, hy + 3, pure);

		// opacity
		int ay = hy + 14;
		Draw.checker(g, x, ay, w, 6);
		int rgb = c.get() & 0xFFFFFF;
		var pose = g.pose();
		pose.pushMatrix();
		pose.translate(x + w, ay);
		pose.scale(-1f, 1f);
		Draw.fadeRight(g, 0, 0, w, 6, 0xFF000000 | rgb);
		pose.popMatrix();
		Draw.border(g, x, ay, w, 6, 1, Theme.BORDER_STRONG);
		ui.draggable(new Key(c, "alpha"), x, ay - 3, w, 12, CursorTypes.POINTING_HAND, (px, py) ->
			c.setAlpha((int) Math.round(Math.max(0, Math.min(1, (px - x) / w)) * 255)));
		knob(g, x + c.alpha() / 255f * w, ay + 3, 0xFF000000 | rgb);

		// hex + chroma + presets
		int ry = ay + 14;
		int hexW = 92;
		textField(ui, hex, x, ry, hexW, 18, Icon.PIPETTE, "#RRGGBB", null);
		if (!ui.focused(hex) && !hex.text.equalsIgnoreCase(c.hex())) hex.set(c.hex());
		Type.LABEL.middle(g, "Chroma", x + hexW + 10, ry, 18, Theme.TEXT_2);
		toggle(ui, new Key(c, "chroma"), x + hexW + 10 + Math.round(Type.LABEL.width("Chroma")) + 6, ry + 3, c.chroma, () -> c.chroma = !c.chroma);
		Type.MONO.right(g, Math.round(c.alpha() / 2.55f) + "%", x + w, ry + (18 - Type.MONO.cap()) / 2f, Theme.TEXT_3);

		int py = ry + 24;
		int sw = 14, gap = 4;
		int count = Math.min(PRESETS.length, (w + gap) / (sw + gap));
		for (int i = 0; i < count; i++) {
			int col = PRESETS[i];
			int px = x + i * (sw + gap);
			boolean hov = ui.clickable(new Key(c, "preset" + i), px, py, sw, sw, (b, mx, my) -> {
				c.set((c.get() & 0xFF000000) | (col & 0xFFFFFF));
				c.chroma = false;
				hex.set(c.hex());
			});
			boolean sel = !c.chroma && (c.get() & 0xFFFFFF) == (col & 0xFFFFFF);
			if (sel || hov) Draw.stroke(g, px - 2, py - 2, sw + 4, sw + 4, 6, sel ? Theme.accent() : Theme.BORDER_STRONG);
			Draw.round(g, px, py, sw, sw, 4, col);
			Draw.border(g, px, py, sw, sw, 4, 0x26FFFFFF);
		}
	}

	private static void knob(GuiGraphics g, float x, float cy, int fill) {
		Draw.circle(g, x + 0.5f, cy + 1, 5f, 0x50000000);
		Draw.circle(g, x, cy, 5f, 0xFFFFFFFF);
		Draw.circle(g, x, cy, 3.5f, fill);
	}

	/** Swatch preview (with checkerboard for transparency). */
	public static void swatch(GuiGraphics g, int x, int y, int size, int argb) {
		Draw.round(g, x, y, size, size, Theme.R_SM, 0xFF3A3A42);
		Draw.checker(g, x + 1, y + 1, size - 2, size - 2);
		Draw.round(g, x, y, size, size, Theme.R_SM, argb);
		Draw.border(g, x, y, size, size, Theme.R_SM, 0x33FFFFFF);
	}

	/** Parse "#RRGGBB" / "RRGGBB". Returns -1 when invalid. */
	public static int parseHex(String s) {
		String t = s.trim();
		if (t.startsWith("#")) t = t.substring(1);
		if (t.length() != 6) return -1;
		try {
			return Integer.parseInt(t, 16);
		} catch (NumberFormatException e) {
			return -1;
		}
	}
}
