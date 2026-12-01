package net.visualpvp.gui;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.CharacterEvent;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.network.chat.Component;
import net.visualpvp.VisualPvP;
import net.visualpvp.hud.HudModule;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.*;
import net.visualpvp.util.FrameTimer;
import net.visualpvp.util.Render2D;
import org.jspecify.annotations.Nullable;
import org.lwjgl.glfw.GLFW;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/** The main client menu: category sidebar, module cards and per-module settings. */
public class ClickGuiScreen extends Screen {
	// palette
	static final int BG = 0xF2101016;
	static final int SIDEBAR = 0xFF0B0B10;
	static final int CARD = 0xFF181822;
	static final int CARD_HOVER = 0xFF20202C;
	static final int TEXT = 0xFFF2F2F7;
	static final int SUBTEXT = 0xFF8C8C9E;
	static final int LINE = 0xFF262632;
	static final int SWITCH_OFF = 0xFF3A3A48;

	private final @Nullable Screen parent;
	private final FrameTimer timer = new FrameTimer();
	private float openAnim;

	private @Nullable Category category; // null = all
	private String search = "";
	private boolean searchFocused;
	private float scroll, scrollTarget;
	private int contentHeight;

	private @Nullable Module settingsModule;
	private float settingsScroll, settingsScrollTarget;
	private int settingsHeight;
	private @Nullable SliderSetting draggingSlider;
	private int sliderX, sliderW;
	private @Nullable ColorSetting expandedColor;
	private @Nullable ColorSetting draggingColor;
	private int colorDragPart; // 1 = sat/bright, 2 = hue, 3 = alpha
	private int pickerX, pickerY;
	private final Map<Object, Float> hoverAnim = new HashMap<>();

	// layout (computed every frame)
	private int px, py, pw, ph;
	private static final int SIDE_W = 112;

	public ClickGuiScreen(@Nullable Screen parent) {
		super(Component.literal(VisualPvP.NAME));
		this.parent = parent;
	}

	public ClickGuiScreen(@Nullable Screen parent, Module openSettingsFor) {
		this(parent);
		this.settingsModule = openSettingsFor;
		this.category = openSettingsFor.category;
	}

	@Override
	public boolean isPauseScreen() { return false; }

	@Override
	public void onClose() {
		VisualPvP.config().save();
		minecraft.setScreen(parent);
	}

	private void layout() {
		pw = Math.min(480, width - 24);
		ph = Math.min(300, height - 24);
		px = (width - pw) / 2;
		py = (height - ph) / 2;
	}

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float delta) {
		if (VisualPvP.theme().blur.on()) {
			super.renderBackground(g, mouseX, mouseY, delta);
		} else {
			g.fillGradient(0, 0, width, height, 0xA0000000, 0xC0000000);
		}
	}

	@Override
	public void render(GuiGraphics g, int mouseX, int mouseY, float delta) {
		float dt = timer.tick();
		boolean anim = VisualPvP.theme().animations.on();
		openAnim = anim ? Render2D.approach(openAnim, 1f, 12f, dt) : 1f;
		scroll = anim ? Render2D.approach(scroll, scrollTarget, 18f, dt) : scrollTarget;
		settingsScroll = anim ? Render2D.approach(settingsScroll, settingsScrollTarget, 18f, dt) : settingsScrollTarget;
		layout();

		var pose = g.pose();
		pose.pushMatrix();
		float s = 0.92f + 0.08f * openAnim;
		pose.translate(width / 2f, height / 2f);
		pose.scale(s, s);
		pose.translate(-width / 2f, -height / 2f + (1f - openAnim) * 10f);

		// shadow + panel
		Render2D.rounded(g, px - 2, py - 1, pw + 4, ph + 4, 10, 0x40000000);
		Render2D.rounded(g, px, py, pw, ph, 8, BG);
		renderSidebar(g, mouseX, mouseY, dt);
		if (settingsModule != null) renderSettings(g, mouseX, mouseY, dt);
		else renderModules(g, mouseX, mouseY, dt);
		pose.popMatrix();
	}

	// ------------------------------------------------------------------ sidebar

	private void renderSidebar(GuiGraphics g, int mx, int my, float dt) {
		Render2D.rounded(g, px, py, SIDE_W, ph, 8, SIDEBAR);
		Render2D.rect(g, px + SIDE_W - 8, py, 8, ph, SIDEBAR);
		Render2D.rect(g, px + SIDE_W, py, 1, ph, LINE);

		// logo
		int lx = px + 12, ly = py + 12;
		Render2D.rounded(g, lx, ly, 18, 18, 5, VisualPvP.accent());
		Render2D.gradientH(g, lx + 3, ly + 15, 12, 1, VisualPvP.accent2(), 0xFFFFFFFF);
		Render2D.centered(g, "V", lx + 9, ly + 5, 0xFFFFFFFF, false);
		Render2D.text(g, "VISUAL", lx + 24, ly + 1, TEXT, false);
		Render2D.text(g, "PvP Client", lx + 24, ly + 10, SUBTEXT, false);

		int y = py + 44;
		Render2D.text(g, "CATEGORIES", px + 12, y, 0xFF5C5C6E, false);
		y += 12;
		y = sideButton(g, mx, my, dt, "★", "All Mods", category == null && settingsModule == null, y, "all");
		for (Category c : Category.values()) {
			y = sideButton(g, mx, my, dt, c.icon, c.title, category == c && settingsModule == null, y, c);
		}

		// HUD editor button
		int bx = px + 8, bw = SIDE_W - 16, bh = 20, by = py + ph - bh - 10;
		boolean hov = Render2D.hover(mx, my, bx, by, bw, bh);
		Render2D.rounded(g, bx, by, bw, bh, 5, hov ? Render2D.lerpColor(VisualPvP.accent(), 0xFFFFFFFF, 0.12f) : VisualPvP.accent());
		Render2D.centered(g, "Edit HUD Layout", bx + bw / 2, by + 6, 0xFFFFFFFF, false);
		Render2D.centered(g, "v1.0 · 1.21.11", px + SIDE_W / 2, by - 12, 0xFF4C4C5C, false);
	}

	private int sideButton(GuiGraphics g, int mx, int my, float dt, String icon, String label, boolean selected, int y, Object key) {
		int x = px + 8, w = SIDE_W - 16, h = 18;
		boolean hov = Render2D.hover(mx, my, x, y, w, h);
		float a = anim(key, hov || selected, dt);
		int bg = selected ? Render2D.withAlpha(VisualPvP.accent(), 0x40) : Render2D.withAlpha(0xFFFFFF, (int) (a * 14));
		Render2D.rounded(g, x, y, w, h, 5, bg);
		if (selected) Render2D.rounded(g, x, y + 4, 2, h - 8, 1, VisualPvP.accent());
		Render2D.text(g, icon, x + 8, y + 5, selected ? VisualPvP.accent() : SUBTEXT, false);
		Render2D.text(g, label, x + 22, y + 5, selected ? TEXT : Render2D.lerpColor(SUBTEXT, TEXT, a), false);
		return y + h + 3;
	}

	private float anim(Object key, boolean on, float dt) {
		float v = hoverAnim.getOrDefault(key, 0f);
		v = Render2D.approach(v, on ? 1f : 0f, 16f, dt);
		hoverAnim.put(key, v);
		return v;
	}

	// ------------------------------------------------------------------ module grid

	private int contentX() { return px + SIDE_W + 12; }
	private int contentW() { return pw - SIDE_W - 24; }
	private int gridTop() { return py + 40; }
	private int gridBottom() { return py + ph - 8; }

	private int columns() { return contentW() >= 330 ? 3 : 2; }

	private List<Module> visibleModules() {
		List<Module> list = new ArrayList<>();
		String q = search.toLowerCase(Locale.ROOT).trim();
		for (Module m : VisualPvP.modules().all()) {
			if (category != null && m.category != category) continue;
			if (!q.isEmpty() && !m.name.toLowerCase(Locale.ROOT).contains(q) && !m.description.toLowerCase(Locale.ROOT).contains(q)) continue;
			list.add(m);
		}
		return list;
	}

	private void renderModules(GuiGraphics g, int mx, int my, float dt) {
		int cx = contentX(), cw = contentW();
		String title = category == null ? "All Mods" : category.title;
		Render2D.text(g, title, cx, py + 16, TEXT, false);
		List<Module> list = visibleModules();
		Render2D.text(g, list.size() + " mods", cx + Render2D.width(title) + 6, py + 16, SUBTEXT, false);

		// search box
		int sw = 120, sx = cx + cw - sw, sy = py + 11, sh = 18;
		Render2D.rounded(g, sx, sy, sw, sh, 5, searchFocused ? 0xFF1E1E2A : CARD);
		if (searchFocused) Render2D.roundedOutline(g, sx, sy, sw, sh, 5, Render2D.withAlpha(VisualPvP.accent(), 0xA0));
		boolean caret = searchFocused && (System.currentTimeMillis() / 500) % 2 == 0;
		String shown = search.isEmpty() && !searchFocused ? "Search mods..." : search + (caret ? "_" : "");
		shown = font.plainSubstrByWidth(shown, sw - 22);
		Render2D.text(g, "⌕", sx + 6, sy + 5, SUBTEXT, false);
		Render2D.text(g, shown, sx + 16, sy + 5, search.isEmpty() && !searchFocused ? 0xFF5C5C6E : TEXT, false);

		int cols = columns();
		int gap = 6;
		int cardW = (cw - gap * (cols - 1)) / cols;
		int cardH = 54;
		int top = gridTop(), bottom = gridBottom();
		int rows = (list.size() + cols - 1) / cols;
		contentHeight = rows * (cardH + gap);
		clampScroll();

		g.enableScissor(cx - 2, top, cx + cw + 2, bottom);
		for (int i = 0; i < list.size(); i++) {
			Module m = list.get(i);
			int x = cx + (i % cols) * (cardW + gap);
			int y = top + (i / cols) * (cardH + gap) - Math.round(scroll);
			if (y + cardH < top || y > bottom) continue;
			renderCard(g, m, x, y, cardW, cardH, mx, my, dt, my >= top && my < bottom);
		}
		g.disableScissor();
		if (list.isEmpty()) Render2D.centered(g, "No mods found", cx + cw / 2, top + 30, SUBTEXT, false);
		renderScrollbar(g, cx + cw + 4, top, bottom - top, scroll, contentHeight);
	}

	private void renderCard(GuiGraphics g, Module m, int x, int y, int w, int h, int mx, int my, float dt, boolean inside) {
		boolean hov = inside && Render2D.hover(mx, my, x, y, w, h);
		float ha = anim(m, hov, dt);
		m.toggleAnim = Render2D.approach(m.toggleAnim, m.isEnabled() ? 1f : 0f, 14f, dt);
		Render2D.rounded(g, x, y, w, h, 6, Render2D.lerpColor(CARD, CARD_HOVER, ha));
		if (m.toggleAnim > 0.01f) {
			Render2D.roundedOutline(g, x, y, w, h, 6, Render2D.withAlpha(VisualPvP.accent(), (int) (m.toggleAnim * 0x90)));
		}
		Render2D.text(g, m.name, x + 8, y + 8, TEXT, false);
		String desc = font.plainSubstrByWidth(m.description, w - 16);
		if (desc.length() < m.description.length() && desc.length() > 2) desc = desc.substring(0, desc.length() - 2) + "..";
		Render2D.text(g, desc, x + 8, y + 20, SUBTEXT, false);

		// gear
		if (!m.getSettings().isEmpty()) {
			boolean gh = inside && Render2D.hover(mx, my, x + w - 20, y + 4, 16, 14);
			Render2D.text(g, "⚙", x + w - 15, y + 7, gh ? VisualPvP.accent() : SUBTEXT, false);
		}
		// category tag
		Render2D.text(g, m.category.title.toUpperCase(Locale.ROOT), x + 8, y + h - 13, 0xFF4E4E60, false);
		drawSwitch(g, x + w - 30, y + h - 16, m.toggleAnim);
	}

	static void drawSwitch(GuiGraphics g, int x, int y, float t) {
		int w = 22, h = 11;
		int bg = Render2D.lerpColor(SWITCH_OFF, VisualPvP.accent(), t);
		Render2D.rounded(g, x, y, w, h, 5, bg);
		int knob = x + 2 + Math.round((w - 11) * t);
		Render2D.rounded(g, knob, y + 2, 7, 7, 3, 0xFFFFFFFF);
	}

	private void renderScrollbar(GuiGraphics g, int x, int y, int h, float scrollPos, int content) {
		if (content <= h) return;
		int barH = Math.max(16, h * h / content);
		int barY = y + Math.round((h - barH) * (scrollPos / (content - h)));
		Render2D.rounded(g, x, y, 3, h, 1, 0x30FFFFFF);
		Render2D.rounded(g, x, barY, 3, barH, 1, Render2D.withAlpha(VisualPvP.accent(), 0xC0));
	}

	private void clampScroll() {
		int max = Math.max(0, contentHeight - (gridBottom() - gridTop()));
		scrollTarget = Math.max(0, Math.min(max, scrollTarget));
		scroll = Math.max(0, Math.min(max, scroll));
	}

	// ------------------------------------------------------------------ settings view

	private static final int ROW_H = 22;

	private int settingsTop() { return py + 46; }

	private void renderSettings(GuiGraphics g, int mx, int my, float dt) {
		Module m = settingsModule;
		int cx = contentX(), cw = contentW();
		// header
		boolean backHov = Render2D.hover(mx, my, cx - 2, py + 10, 20, 20);
		Render2D.rounded(g, cx - 2, py + 10, 20, 20, 5, backHov ? CARD_HOVER : CARD);
		Render2D.centered(g, "<", cx + 8, py + 16, TEXT, false);
		Render2D.text(g, m.name, cx + 26, py + 11, TEXT, false);
		Render2D.text(g, font.plainSubstrByWidth(m.description, cw - 110), cx + 26, py + 22, SUBTEXT, false);
		m.toggleAnim = Render2D.approach(m.toggleAnim, m.isEnabled() ? 1f : 0f, 14f, dt);
		drawSwitch(g, cx + cw - 22, py + 15, m.toggleAnim);
		boolean resetHov = Render2D.hover(mx, my, cx + cw - 64, py + 13, 36, 14);
		Render2D.text(g, "Reset", cx + cw - 60, py + 16, resetHov ? 0xFFFF6B6B : SUBTEXT, false);
		Render2D.rect(g, cx, py + 38, cw, 1, LINE);

		int top = settingsTop(), bottom = gridBottom();
		int y = top - Math.round(settingsScroll);
		g.enableScissor(cx - 2, top, cx + cw + 2, bottom);
		int start = y;
		for (Setting<?> s : m.getSettings()) {
			if (!s.isVisible()) continue;
			int h = settingHeight(s);
			if (y + h >= top && y <= bottom) renderSetting(g, s, cx, y, cw, mx, my, dt, my >= top && my < bottom);
			y += h + 4;
		}
		if (m instanceof HudModule) {
			boolean hov = Render2D.hover(mx, my, cx, y, cw, 18) && my >= top && my < bottom;
			Render2D.rounded(g, cx, y, cw, 18, 5, hov ? CARD_HOVER : CARD);
			Render2D.centered(g, "Move in HUD editor  →", cx + cw / 2, y + 5, VisualPvP.accent(), false);
			y += 22;
		}
		settingsHeight = y - start;
		g.disableScissor();
		int max = Math.max(0, settingsHeight - (bottom - top));
		settingsScrollTarget = Math.max(0, Math.min(max, settingsScrollTarget));
		renderScrollbar(g, cx + cw + 4, top, bottom - top, settingsScroll, settingsHeight);
	}

	private int settingHeight(Setting<?> s) {
		if (s == expandedColor) return ROW_H + 72;
		return ROW_H;
	}

	private void renderSetting(GuiGraphics g, Setting<?> s, int x, int y, int w, int mx, int my, float dt, boolean inside) {
		boolean hov = inside && Render2D.hover(mx, my, x, y, w, ROW_H);
		float ha = anim(s, hov, dt);
		Render2D.rounded(g, x, y, w, settingHeight(s), 5, Render2D.lerpColor(CARD, CARD_HOVER, ha * 0.6f));
		Render2D.text(g, s.name, x + 8, y + 7, TEXT, false);
		int right = x + w - 8;
		if (s instanceof BoolSetting b) {
			float t = anim("sw:" + System.identityHashCode(b), b.on(), dt);
			drawSwitch(g, right - 22, y + 6, t);
		} else if (s instanceof SliderSetting sl) {
			int tw = Math.min(120, w / 2 - 20);
			int tx = right - tw - 34, ty = y + 10;
			float f = (float) ((sl.get() - sl.min) / (sl.max - sl.min));
			Render2D.rounded(g, tx, ty, tw, 3, 1, SWITCH_OFF);
			Render2D.rounded(g, tx, ty, Math.max(3, Math.round(tw * f)), 3, 1, VisualPvP.accent());
			int kx = tx + Math.round(tw * f);
			Render2D.rounded(g, kx - 3, ty - 2, 7, 7, 3, 0xFFFFFFFF);
			String v = sl.display();
			Render2D.text(g, v, right - Render2D.width(v), y + 7, SUBTEXT, false);
		} else if (s instanceof ModeSetting md) {
			String v = md.get();
			int vw = Render2D.width(v);
			int bx = right - vw - 26;
			Render2D.rounded(g, bx, y + 4, vw + 26, 14, 4, 0xFF242430);
			Render2D.text(g, "‹", bx + 4, y + 7, SUBTEXT, false);
			Render2D.text(g, v, bx + 13, y + 7, VisualPvP.accent(), false);
			Render2D.text(g, "›", bx + vw + 17, y + 7, SUBTEXT, false);
		} else if (s instanceof ColorSetting c) {
			String hex = c.chroma ? "Chroma" : c.hex();
			Render2D.text(g, hex, right - 26 - Render2D.width(hex), y + 7, SUBTEXT, false);
			Render2D.rounded(g, right - 20, y + 4, 20, 14, 4, 0xFF000000 | c.color());
			Render2D.roundedOutline(g, right - 20, y + 4, 20, 14, 4, 0x40FFFFFF);
			if (s == expandedColor) renderPicker(g, c, x + 8, y + ROW_H, w - 16, mx, my, dt);
		}
	}

	private void renderPicker(GuiGraphics g, ColorSetting c, int x, int y, int w, int mx, int my, float dt) {
		float[] hsb = c.hsb();
		int size = 60;
		pickerX = x;
		pickerY = y;
		// saturation/brightness square
		for (int i = 0; i < size; i++) {
			int top = 0xFF000000 | (java.awt.Color.HSBtoRGB(hsb[0], i / (float) (size - 1), 1f) & 0xFFFFFF);
			g.fillGradient(x + i, y, x + i + 1, y + size, top, 0xFF000000);
		}
		int sx = x + Math.round(hsb[1] * (size - 1)), sy = y + Math.round((1 - hsb[2]) * (size - 1));
		Render2D.rect(g, sx - 2, sy - 2, 5, 5, 0xFF000000);
		Render2D.rect(g, sx - 1, sy - 1, 3, 3, 0xFFFFFFFF);
		// hue bar
		int hx = x + size + 8;
		for (int i = 0; i < size; i++) {
			Render2D.rect(g, hx, y + i, 10, 1, 0xFF000000 | java.awt.Color.HSBtoRGB(i / (float) size, 1f, 1f));
		}
		Render2D.rect(g, hx - 1, y + Math.round(hsb[0] * (size - 1)) - 1, 12, 3, 0xFFFFFFFF);
		// alpha bar
		int ax = hx + 18;
		int rgb = c.get() & 0xFFFFFF;
		g.fillGradient(ax, y, ax + 10, y + size, 0xFF000000 | rgb, rgb);
		Render2D.rect(g, ax - 1, y + Math.round((1 - c.alpha() / 255f) * (size - 1)) - 1, 12, 3, 0xFFFFFFFF);
		// chroma + presets
		int ox = ax + 22;
		Render2D.text(g, "Chroma", ox, y + 2, TEXT, false);
		drawSwitch(g, ox + 44, y + 1, anim("chroma:" + System.identityHashCode(c), c.chroma, dt));
		int[] presets = {0xFFFFFFFF, 0xFFFF5555, 0xFFFFAA00, 0xFFFFFF55, 0xFF55FF55, 0xFF55FFFF, 0xFF5599FF, 0xFFB48CFF, 0xFFFF55FF, 0xFF000000};
		for (int i = 0; i < presets.length; i++) {
			int bx = ox + (i % 5) * 13, by = y + 18 + (i / 5) * 13;
			Render2D.rounded(g, bx, by, 10, 10, 3, presets[i]);
		}
		Render2D.text(g, "A " + c.alpha(), ox, y + 50, SUBTEXT, false);
	}

	// ------------------------------------------------------------------ input

	@Override
	public boolean mouseClicked(MouseButtonEvent event, boolean doubleClick) {
		if (openAnim < 0.6f) return true;
		double mx = event.x(), my = event.y();
		int button = event.button();
		layout();

		// sidebar
		int y = py + 56;
		if (Render2D.hover(mx, my, px + 8, y, SIDE_W - 16, 18)) { selectCategory(null); return true; }
		y += 21;
		for (Category c : Category.values()) {
			if (Render2D.hover(mx, my, px + 8, y, SIDE_W - 16, 18)) { selectCategory(c); return true; }
			y += 21;
		}
		int bx = px + 8, bw = SIDE_W - 16, bh = 20, by = py + ph - bh - 10;
		if (Render2D.hover(mx, my, bx, by, bw, bh)) {
			minecraft.setScreen(new HudEditorScreen(this));
			return true;
		}

		if (settingsModule != null) return clickSettings(mx, my, button);

		int cx = contentX(), cw = contentW();
		int sw = 120, sx = cx + cw - sw, sy = py + 11;
		searchFocused = Render2D.hover(mx, my, sx, sy, sw, 18);
		if (searchFocused) return true;

		int top = gridTop(), bottom = gridBottom();
		if (my < top || my >= bottom) return super.mouseClicked(event, doubleClick);
		List<Module> list = visibleModules();
		int cols = columns(), gap = 6;
		int cardW = (cw - gap * (cols - 1)) / cols, cardH = 54;
		for (int i = 0; i < list.size(); i++) {
			Module m = list.get(i);
			int x = cx + (i % cols) * (cardW + gap);
			int yy = top + (i / cols) * (cardH + gap) - Math.round(scroll);
			if (!Render2D.hover(mx, my, x, yy, cardW, cardH)) continue;
			boolean gear = Render2D.hover(mx, my, x + cardW - 20, yy + 4, 16, 14);
			if ((button == 1 || gear) && !m.getSettings().isEmpty()) {
				openSettings(m);
			} else if (button == 0) {
				m.toggle();
				click();
			}
			return true;
		}
		return super.mouseClicked(event, doubleClick);
	}

	private void selectCategory(@Nullable Category c) {
		category = c;
		settingsModule = null;
		expandedColor = null;
		scroll = scrollTarget = 0;
		click();
	}

	public void openSettings(Module m) {
		settingsModule = m;
		expandedColor = null;
		settingsScroll = settingsScrollTarget = 0;
		click();
	}

	private boolean clickSettings(double mx, double my, int button) {
		Module m = settingsModule;
		int cx = contentX(), cw = contentW();
		if (Render2D.hover(mx, my, cx - 2, py + 10, 20, 20)) { settingsModule = null; click(); return true; }
		if (Render2D.hover(mx, my, cx + cw - 24, py + 13, 26, 15)) { m.toggle(); click(); return true; }
		if (Render2D.hover(mx, my, cx + cw - 64, py + 13, 36, 14)) {
			for (Setting<?> s : m.getSettings()) s.reset();
			if (m instanceof HudModule h) h.resetPosition();
			click();
			return true;
		}
		int top = settingsTop(), bottom = gridBottom();
		if (my < top || my >= bottom) return true;
		int y = top - Math.round(settingsScroll);
		for (Setting<?> s : m.getSettings()) {
			if (!s.isVisible()) continue;
			int h = settingHeight(s);
			if (Render2D.hover(mx, my, cx, y, cw, h)) {
				clickSetting(s, mx, my, cx, y, cw, button);
				return true;
			}
			y += h + 4;
		}
		if (m instanceof HudModule && Render2D.hover(mx, my, cx, y, cw, 18)) {
			minecraft.setScreen(new HudEditorScreen(this));
			return true;
		}
		return true;
	}

	private void clickSetting(Setting<?> s, double mx, double my, int x, int y, int w, int button) {
		int right = x + w - 8;
		if (s instanceof BoolSetting b) {
			b.toggle();
			click();
		} else if (s instanceof SliderSetting sl) {
			int tw = Math.min(120, w / 2 - 20);
			int tx = right - tw - 34;
			if (mx >= tx - 4 && mx <= tx + tw + 4) {
				draggingSlider = sl;
				sliderX = tx;
				sliderW = tw;
				dragSlider(mx);
			}
		} else if (s instanceof ModeSetting md) {
			md.cycle(button == 1 ? -1 : 1);
			click();
		} else if (s instanceof ColorSetting c) {
			if (my < y + ROW_H) {
				expandedColor = expandedColor == c ? null : c;
				click();
				return;
			}
			int size = 60;
			int px0 = x + 8, py0 = y + ROW_H;
			int hx = px0 + size + 8, ax = hx + 18, ox = ax + 22;
			pickerY = py0;
			pickerX = px0;
			if (Render2D.hover(mx, my, px0, py0, size, size)) { draggingColor = c; colorDragPart = 1; dragColor(mx, my); }
			else if (Render2D.hover(mx, my, hx - 1, py0, 12, size)) { draggingColor = c; colorDragPart = 2; dragColor(mx, my); }
			else if (Render2D.hover(mx, my, ax - 1, py0, 12, size)) { draggingColor = c; colorDragPart = 3; dragColor(mx, my); }
			else if (Render2D.hover(mx, my, ox + 44, py0 + 1, 22, 11)) { c.chroma = !c.chroma; click(); }
			else {
				int[] presets = {0xFFFFFFFF, 0xFFFF5555, 0xFFFFAA00, 0xFFFFFF55, 0xFF55FF55, 0xFF55FFFF, 0xFF5599FF, 0xFFB48CFF, 0xFFFF55FF, 0xFF000000};
				for (int i = 0; i < presets.length; i++) {
					int bx = ox + (i % 5) * 13, by = py0 + 18 + (i / 5) * 13;
					if (Render2D.hover(mx, my, bx, by, 10, 10)) {
						c.set((c.get() & 0xFF000000) | (presets[i] & 0xFFFFFF));
						c.chroma = false;
						click();
					}
				}
			}
		}
	}

	private void dragSlider(double mx) {
		SliderSetting sl = draggingSlider;
		double f = Math.max(0, Math.min(1, (mx - sliderX) / sliderW));
		sl.set(sl.min + (sl.max - sl.min) * f);
	}

	private void dragColor(double mx, double my) {
		ColorSetting c = draggingColor;
		int size = 60;
		float fy = (float) Math.max(0, Math.min(1, (my - pickerY) / (size - 1)));
		float[] hsb = c.hsb();
		switch (colorDragPart) {
			case 1 -> {
				float fx = (float) Math.max(0, Math.min(1, (mx - pickerX) / (size - 1)));
				c.setHsb(hsb[0], fx, 1 - fy);
			}
			case 2 -> c.setHsb(Math.min(0.999f, fy), Math.max(hsb[1], 0.05f), Math.max(hsb[2], 0.05f));
			case 3 -> c.setAlpha(Math.round((1 - fy) * 255));
			default -> {}
		}
		c.chroma = false;
	}

	@Override
	public boolean mouseDragged(MouseButtonEvent event, double dx, double dy) {
		if (draggingSlider != null) { dragSlider(event.x()); return true; }
		if (draggingColor != null) { dragColor(event.x(), event.y()); return true; }
		return super.mouseDragged(event, dx, dy);
	}

	@Override
	public boolean mouseReleased(MouseButtonEvent event) {
		draggingSlider = null;
		draggingColor = null;
		return super.mouseReleased(event);
	}

	@Override
	public boolean mouseScrolled(double mx, double my, double h, double v) {
		if (settingsModule != null) settingsScrollTarget -= (float) v * 24;
		else scrollTarget -= (float) v * 30;
		return true;
	}

	@Override
	public boolean keyPressed(KeyEvent event) {
		if (searchFocused) {
			if (event.key() == GLFW.GLFW_KEY_BACKSPACE && !search.isEmpty()) {
				search = event.hasControlDown() ? "" : search.substring(0, search.length() - 1);
				scrollTarget = 0;
				return true;
			}
			if (event.key() == GLFW.GLFW_KEY_ESCAPE || event.key() == GLFW.GLFW_KEY_ENTER) {
				searchFocused = false;
				return true;
			}
			return true;
		}
		if (event.key() == GLFW.GLFW_KEY_ESCAPE && settingsModule != null) {
			settingsModule = null;
			return true;
		}
		if (VisualPvP.menuKey.matches(event)) {
			onClose();
			return true;
		}
		return super.keyPressed(event);
	}

	@Override
	public boolean charTyped(CharacterEvent event) {
		if (!searchFocused) {
			if (settingsModule == null && Character.isLetterOrDigit(event.codepoint())) {
				searchFocused = true;
			} else {
				return false;
			}
		}
		if (search.length() < 32) {
			search += event.codepointAsString();
			scrollTarget = 0;
		}
		return true;
	}

	private void click() {
		minecraft.getSoundManager().play(net.minecraft.client.resources.sounds.SimpleSoundInstance.forUI(net.minecraft.sounds.SoundEvents.UI_BUTTON_CLICK.value(), 1.6f, 0.25f));
	}
}
