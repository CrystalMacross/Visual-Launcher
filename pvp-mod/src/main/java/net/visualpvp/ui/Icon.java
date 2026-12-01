package net.visualpvp.ui;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.FontDescription;
import net.minecraft.network.chat.Style;
import net.minecraft.resources.Identifier;

/** Lucide icons rendered from the bundled icon font (see tools/gen_ui_assets.py). */
public enum Icon {
	SEARCH(0xe151), X(0xe1b2), CHEVRON_LEFT(0xe06e), CHEVRON_RIGHT(0xe06f), CHEVRON_DOWN(0xe06d), CHEVRON_UP(0xe070),
	CHECK(0xe06c), SLIDERS(0xe29a), ROTATE_CCW(0xe148), LAYOUT_GRID(0xe0ff), LAYOUT_DASHBOARD(0xe1c1),
	SPARKLES(0xe412), ZAP(0xe1b4), SWORDS(0xe2b4), EYE(0xe0ba), EYE_OFF(0xe0bb), WRENCH(0xe1b1), PALETTE(0xe1dd),
	LAYERS(0xe529), MOVE(0xe121), PLUS(0xe13d), MINUS(0xe11c), POWER(0xe140), INFO(0xe0f9), KEYBOARD(0xe284),
	MONITOR(0xe11d), GAMEPAD(0xe0df), USERS(0xe1a4), LOG_OUT(0xe10e), GLOBE(0xe0e8), GAUGE(0xe1bf),
	MOUSE_CLICK(0xe120), WIFI(0xe1ae), SHIELD(0xe158), FLASK(0xe0d5), MAP_PIN(0xe111), COMPASS(0xe09b),
	RULER(0xe14b), FLAME(0xe0d2), CLOCK(0xe087), ACTIVITY(0xe038), SERVER(0xe153), MEMORY(0xe445),
	HEART_PULSE(0xe36e), STAMP(0xe3bb), FOOTPRINTS(0xe3b9), CROSSHAIR(0xe0ac), DROPLET(0xe0b4),
	CAMERA_OFF(0xe065), FLAME_KINDLING(0xe53a), BOX(0xe061), ZOOM_IN(0xe1b6), SUN(0xe178), SUN_MOON(0xe2b2),
	CLOUD_SUN(0xe216), PANEL_TOP(0xe435), MESSAGE(0xe117), PARTY(0xe343), CIRCLE_CHECK(0xe226), PIPETTE(0xe13b),
	SETTINGS(0xe154), APP_WINDOW(0xe426), TARGET(0xe180), ARROW_RIGHT(0xe049), BOXES(0xe2d0), USER(0xe19f),
	COMMAND(0xe09a), STAR(0xe176), SCAN(0xe257);

	private static final int[] SIZES = {7, 8, 10, 12, 16};
	private static final Style[][] STYLES = new Style[SIZES.length][4];

	static {
		for (int i = 0; i < SIZES.length; i++) {
			for (int s = 0; s < 4; s++) {
				Identifier id = Identifier.fromNamespaceAndPath("visualpvp", "icon" + SIZES[i] + "_" + (s + 1));
				STYLES[i][s] = Style.EMPTY.withFont(new FontDescription.Resource(id));
			}
		}
	}

	private final String glyph;

	Icon(int codepoint) { this.glyph = new String(Character.toChars(codepoint)); }

	/** Draw the icon in the square [x, y, size, size]. Supported sizes: 7, 8, 10, 12, 16. */
	public void draw(GuiGraphics g, float x, float y, int size, int color) {
		if ((color >>> 24) == 0) return;
		int idx = 0;
		for (int i = 0; i < SIZES.length; i++) if (SIZES[i] <= size) idx = i;
		int px = SIZES[idx];
		var pose = g.pose();
		pose.pushMatrix();
		// Lucide glyphs sit on the baseline and are exactly one em high.
		float off = (size - px) / 2f;
		pose.translate(x + off, y + off + px - 7f);
		g.drawString(Minecraft.getInstance().font, Component.literal(glyph).withStyle(STYLES[idx][Type.scaleIndex()]), 0, 0, Colors.opaque(color), false);
		pose.popMatrix();
	}

	/** Draw centred in a box. */
	public void center(GuiGraphics g, float x, float y, float w, float h, int size, int color) {
		draw(g, x + (w - size) / 2f, y + (h - size) / 2f, size, color);
	}
}
