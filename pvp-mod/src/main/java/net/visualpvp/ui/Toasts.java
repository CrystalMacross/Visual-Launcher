package net.visualpvp.ui;

import net.minecraft.client.gui.GuiGraphics;

import java.util.ArrayList;
import java.util.List;

/** Small transient confirmations ("Settings reset", "Layout saved"). */
public final class Toasts {
	private record Toast(Icon icon, String text, long created) {}

	private static final List<Toast> TOASTS = new ArrayList<>();
	private static final long LIFE = 2200;

	private Toasts() {}

	public static void show(Icon icon, String text) {
		TOASTS.removeIf(t -> t.text.equals(text));
		TOASTS.add(new Toast(icon, text, System.currentTimeMillis()));
		if (TOASTS.size() > 3) TOASTS.remove(0);
	}

	/** Render stacked at the bottom centre of the screen. */
	public static void render(GuiGraphics g, int screenW, int screenH) {
		long now = System.currentTimeMillis();
		TOASTS.removeIf(t -> now - t.created > LIFE);
		int y = screenH - 12;
		for (int i = TOASTS.size() - 1; i >= 0; i--) {
			Toast t = TOASTS.get(i);
			float age = (now - t.created) / (float) LIFE;
			float in = Math.min(1f, (now - t.created) / 180f);
			float out = Math.min(1f, (LIFE - (now - t.created)) / 250f);
			float a = Math.min(in, out);
			int w = Math.round(Type.LABEL.width(t.text)) + 34;
			int h = 22;
			int x = (screenW - w) / 2;
			int ty = y - h + Math.round((1 - in) * 6);
			Draw.shadow(g, x, ty, w, h, false, 0.5f * a);
			Draw.card(g, x, ty, w, h, Theme.R_MD, Colors.fade(Theme.OVERLAY, a), Colors.fade(Theme.BORDER_STRONG, a));
			Draw.circle(g, x + 13, ty + h / 2f, 6, Colors.fade(Theme.accent(0x33), a));
			t.icon.center(g, x + 7, ty, 12, h, 8, Colors.fade(Theme.accent(), a));
			Type.LABEL.middle(g, t.text, x + 24, ty, h, Colors.fade(Theme.TEXT, a));
			y -= h + 6;
			if (age > 1) break;
		}
	}
}
