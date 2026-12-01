package net.visualpvp.ui;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.FontDescription;
import net.minecraft.network.chat.Style;
import net.minecraft.resources.Identifier;

/**
 * Typography scale (Geist). Every style exists once per GUI scale so glyphs are rasterised
 * at the physical pixel size and stay crisp. Positions are given as the top of the cap height,
 * which makes vertical centring predictable.
 */
public enum Type {
	CAPTION("caption", 6.5f),
	BODY("body", 8f),
	LABEL("label", 8f),
	HEADING("heading", 10f),
	TITLE("title", 13f),
	DISPLAY("display", 28f),
	MONO("mono", 7f);

	private static final float CAP_RATIO = 0.71f;
	/** Minecraft places TrueType baselines 7 GUI pixels below the draw position. */
	private static final float BASELINE = 7f;

	public final float size;
	private final Style[] styles = new Style[4];

	Type(String name, float size) {
		this.size = size;
		for (int i = 0; i < 4; i++) {
			Identifier id = Identifier.fromNamespaceAndPath("visualpvp", name + "_" + (i + 1));
			styles[i] = Style.EMPTY.withFont(new FontDescription.Resource(id));
		}
	}

	static int scaleIndex() {
		int s = Minecraft.getInstance().getWindow().getGuiScale();
		return Math.max(1, Math.min(4, s)) - 1;
	}

	private static Font font() { return Minecraft.getInstance().font; }

	public Component text(String s) { return Component.literal(s).withStyle(styles[scaleIndex()]); }

	/** Height of capital letters in GUI pixels. */
	public float cap() { return size * CAP_RATIO; }

	public float width(String s) {
		return font().getSplitter().stringWidth(text(s));
	}

	/** Draw with the top of the capitals at {@code top}. */
	public void draw(GuiGraphics g, String s, float x, float top, int color) {
		draw(g, s, x, top, color, false);
	}

	public void draw(GuiGraphics g, String s, float x, float top, int color, boolean shadow) {
		if (s.isEmpty() || (color >>> 24) == 0) return;
		var pose = g.pose();
		pose.pushMatrix();
		pose.translate(x, top + cap() - BASELINE);
		g.drawString(font(), text(s), 0, 0, Colors.opaque(color), shadow);
		pose.popMatrix();
	}

	/** Vertically centre the capitals inside [y, y+h]. */
	public void middle(GuiGraphics g, String s, float x, float y, float h, int color) {
		draw(g, s, x, y + (h - cap()) / 2f, color);
	}

	public void centered(GuiGraphics g, String s, float cx, float top, int color) {
		draw(g, s, cx - width(s) / 2f, top, color);
	}

	public void centered(GuiGraphics g, String s, float cx, float top, int color, boolean shadow) {
		draw(g, s, cx - width(s) / 2f, top, color, shadow);
	}

	public void right(GuiGraphics g, String s, float rightX, float top, int color) {
		draw(g, s, rightX - width(s), top, color);
	}

	/** Cut the string so it fits {@code max} pixels, ending in an ellipsis. */
	public String ellipsize(String s, float max) {
		if (width(s) <= max) return s;
		String dots = "…";
		float dw = width(dots);
		int lo = 0, hi = s.length();
		while (lo < hi) {
			int mid = (lo + hi + 1) / 2;
			if (width(s.substring(0, mid)) + dw <= max) lo = mid; else hi = mid - 1;
		}
		return s.substring(0, lo).stripTrailing() + dots;
	}
}
