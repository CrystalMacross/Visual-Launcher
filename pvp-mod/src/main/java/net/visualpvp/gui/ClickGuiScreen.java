package net.visualpvp.gui;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.CharacterEvent;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.network.chat.Component;
import net.visualpvp.VisualPvP;
import net.visualpvp.hud.HudModule;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.*;
import net.visualpvp.ui.*;
import org.jspecify.annotations.Nullable;
import org.lwjgl.glfw.GLFW;

import java.util.*;

/** Client menu: sidebar navigation, searchable module grid and a per-module settings view. */
public class ClickGuiScreen extends UiScreen {
	/** Sidebar filters. */
	private enum Filter { ALL, ACTIVE, CATEGORY }

	private record Key(Object a, Object b) {}

	private static final int HEADER_H = 50, P = 16, CARD_MIN_W = 156, CARD_H = 68, GAP = 8, ROW_H = 32;

	private final @Nullable Screen parent;
	private Filter filter = Filter.ALL;
	private @Nullable Category category;
	private @Nullable Module detail;
	private final TextField search = new TextField(32, cp -> true);
	private final Map<ColorSetting, TextField> hexFields = new HashMap<>();
	private @Nullable ColorSetting expandedColor;
	private @Nullable ModeSetting openSelect;
	private float gridScroll, gridScrollTarget, detailScroll, detailScrollTarget;
	private long lastScroll;
	/** The '/' that focused the search field must not be typed into it. */
	private boolean swallowSlash;
	/** Module whose toggle key is being recorded. */
	private @Nullable Module binding;

	// window geometry (computed each frame)
	private int wx, wy, ww, wh, sideW;
	/** False when the sidebar is too short for its footer; the editor button moves to the header. */
	private boolean footerFits = true;

	public ClickGuiScreen(@Nullable Screen parent) {
		super(Component.literal(VisualPvP.NAME));
		this.parent = parent;
		search.onChange(s -> gridScrollTarget = 0);
	}

	public ClickGuiScreen(@Nullable Screen parent, Module openSettingsFor) {
		this(parent);
		this.detail = openSettingsFor;
		this.filter = Filter.CATEGORY;
		this.category = openSettingsFor.category;
	}

	public void openSettings(Module m) {
		detail = m;
		expandedColor = null;
		openSelect = null;
		detailScroll = detailScrollTarget = 0;
		ui.anim.set(new Key("view", "detail"), 0f);
	}

	private void closeSettings() {
		binding = null;
		detail = null;
		expandedColor = null;
		openSelect = null;
	}

	@Override
	public void onClose() {
		VisualPvP.config().save();
		minecraft.setScreen(parent);
	}

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float delta) {
		if (VisualPvP.theme().blur.on()) super.renderBackground(g, mouseX, mouseY, delta);
		Draw.gradientV(g, 0, 0, width, height, Theme.glass(0x99050608), Theme.glass(0xCC050608));
	}

	// ================================================================== layout

	@Override
	protected void build(Ui ui) {
		GuiGraphics g = ui.g;
		ww = Math.max(320, Math.min(620, width - 24));
		wh = Math.max(200, Math.min(380, height - 16));
		wx = (width - ww) / 2;
		wy = (height - wh) / 2;
		sideW = ww < 460 ? 44 : 150;

		Draw.shadow(g, wx, wy, ww, wh, true, 0.9f * VisualPvP.theme().opacity.f() / 100f);
		Draw.round(g, wx, wy, ww, wh, Theme.R_XL, Theme.glass(Theme.SIDEBAR));
		Draw.round(g, wx + sideW, wy, ww - sideW, wh, Theme.R_XL, Theme.glass(Theme.WINDOW));
		Draw.rect(g, wx + sideW, wy, Theme.R_XL, wh, Theme.glass(Theme.WINDOW));
		Draw.vline(g, wx + sideW, wy, wh, Theme.DIVIDER);
		// faint accent glow in the top-right corner of the content area
		ui.pushClip(wx + sideW, wy, ww - sideW, wh);
		Draw.glow(g, wx + ww - 40, wy - 10, 120, Theme.accent(0x0C));
		ui.popClip();
		Draw.border(g, wx, wy, ww, wh, Theme.R_XL, Theme.BORDER_STRONG);

		sidebar(ui);
		if (detail != null) detailView(ui, detail);
		else gridView(ui);
	}

	// ================================================================== sidebar

	private void sidebar(Ui ui) {
		GuiGraphics g = ui.g;
		boolean compact = sideW < 100;
		int x = wx + (compact ? 0 : 10), w = compact ? sideW : sideW - 20;
		int y = wy + 14;
		if (compact) {
			Widgets.logo(g, wx + (sideW - 20) / 2, y, 20);
		} else {
			Widgets.logo(g, x + 2, y, 20);
			Type.LABEL.draw(g, VisualPvP.NAME, x + 30, y + 3, Theme.TEXT);
			Type.CAPTION.draw(g, "PvP · v1.0", x + 30, y + 13, Theme.TEXT_3);
		}
		y += 36;

		List<Module> all = VisualPvP.modules().all();
		long active = all.stream().filter(Module::isEnabled).count();
		if (!compact) { Widgets.sectionLabel(g, x + 6, y, "Library"); y += 12; }
		y = nav(ui, x, y, w, compact, Icon.LAYOUT_GRID, "All mods", all.size(), filter == Filter.ALL, () -> select(Filter.ALL, null));
		y = nav(ui, x, y, w, compact, Icon.CIRCLE_CHECK, "Active", (int) active, filter == Filter.ACTIVE, () -> select(Filter.ACTIVE, null));
		y += compact ? 8 : 10;
		if (!compact) { Widgets.sectionLabel(g, x + 6, y, "Categories"); y += 12; }
		for (Category c : Category.values()) {
			int count = (int) all.stream().filter(m -> m.category == c).count();
			y = nav(ui, x, y, w, compact, ModuleIcons.of(c), c.title, count, filter == Filter.CATEGORY && category == c, () -> select(Filter.CATEGORY, c));
		}

		// footer (only when it fits below the navigation)
		int fy = wy + wh - (compact ? 34 : 50);
		footerFits = fy >= y + 6;
		if (!footerFits) return;
		if (compact) {
			Widgets.button(ui, "hud-editor", wx + 8, fy, sideW - 16, 24, Icon.MOVE, "", Widgets.Variant.SECONDARY, this::openEditor);
			Widgets.tooltip(ui, "hud-editor", ui.hover(wx + 8, fy, sideW - 16, 24), "Edit HUD layout");
		} else {
			Widgets.button(ui, "hud-editor", x, fy, w, 24, Icon.MOVE, "Edit HUD layout", Widgets.Variant.SECONDARY, this::openEditor);
			Draw.circle(g, x + 9, fy + 36, 2.5f, Theme.SUCCESS);
			Type.CAPTION.draw(g, "Minecraft 1.21.11", x + 16, fy + 34, Theme.TEXT_3);
		}
	}

	private int nav(Ui ui, int x, int y, int w, boolean compact, Icon icon, String label, int count, boolean selected, Runnable action) {
		GuiGraphics g = ui.g;
		int h = compact ? 26 : 22;
		int bx = compact ? x + 8 : x, bw = compact ? w - 16 : w;
		boolean hov = ui.clickable(new Key("nav", label), bx, y, bw, h, (b, mx, my) -> action.run());
		float t = ui.anim.of(new Key("nav-h", label), hov, 22f);
		float s = ui.anim.of(new Key("nav-s", label), selected, 18f);
		if (s > 0.01f) {
			Draw.round(g, bx, y, bw, h, Theme.R_MD, Colors.fade(Theme.glass(Theme.SURFACE_ACTIVE), s));
			Draw.border(g, bx, y, bw, h, Theme.R_MD, Colors.fade(Theme.BORDER, s));
		} else if (t > 0.01f) {
			Draw.round(g, bx, y, bw, h, Theme.R_MD, Colors.withAlpha(0xFFFFFF, Math.round(10 * t)));
		}
		int ic = Colors.lerp(Colors.lerp(Theme.TEXT_3, Theme.TEXT_2, t), Theme.accent(), s);
		if (compact) {
			icon.center(g, bx, y, bw, h, 12, ic);
			Widgets.tooltip(ui, new Key("tip", label), hov, label + "  ·  " + count);
		} else {
			icon.draw(g, bx + 7, y + (h - 10) / 2f, 10, ic);
			Type.BODY.middle(g, label, bx + 23, y, h, Colors.lerp(Colors.lerp(Theme.TEXT_2, Theme.TEXT, t), Theme.TEXT, s));
			Type.MONO.right(g, String.valueOf(count), bx + bw - 7, y + (h - Type.MONO.cap()) / 2f, selected ? Theme.TEXT_2 : Theme.TEXT_4);
		}
		return y + h + 2;
	}

	private void select(Filter f, @Nullable Category c) {
		filter = f;
		category = c;
		closeSettings();
		gridScroll = gridScrollTarget = 0;
	}

	private void openEditor() {
		minecraft.setScreen(new HudEditorScreen(this));
	}

	// ================================================================== module grid

	private List<Module> visibleModules() {
		String q = search.text.toLowerCase(Locale.ROOT).trim();
		List<Module> list = new ArrayList<>();
		for (Module m : VisualPvP.modules().all()) {
			if (filter == Filter.ACTIVE && !m.isEnabled()) continue;
			if (filter == Filter.CATEGORY && m.category != category) continue;
			if (!q.isEmpty() && !m.name.toLowerCase(Locale.ROOT).contains(q)
				&& !m.description.toLowerCase(Locale.ROOT).contains(q)
				&& !m.category.title.toLowerCase(Locale.ROOT).contains(q)) continue;
			list.add(m);
		}
		return list;
	}

	private String viewTitle() {
		return switch (filter) {
			case ALL -> "All mods";
			case ACTIVE -> "Active";
			case CATEGORY -> category == null ? "Mods" : category.title;
		};
	}

	private void gridView(Ui ui) {
		GuiGraphics g = ui.g;
		int cx = wx + sideW + P, cw = ww - sideW - P * 2;
		List<Module> list = visibleModules();
		long enabled = list.stream().filter(Module::isEnabled).count();

		// header
		int sw = Math.min(180, Math.max(110, cw / 2 - 10));
		int headerRight = cx + cw;
		if (!footerFits) {
			Widgets.button(ui, "hud-editor-header", headerRight - 22, wy + 14, 22, 22, Icon.MOVE, "", Widgets.Variant.SECONDARY, this::openEditor);
			Widgets.tooltip(ui, "hud-editor-header", ui.hover(headerRight - 22, wy + 14, 22, 22), "Edit HUD layout");
			headerRight -= 28;
		}
		Type.HEADING.draw(g, viewTitle(), cx, wy + 15, Theme.TEXT);
		String sub = list.size() + (list.size() == 1 ? " mod" : " mods") + "  ·  " + enabled + " active";
		Type.CAPTION.draw(g, Type.CAPTION.ellipsize(sub, headerRight - sw - 12 - cx), cx, wy + 31, Theme.TEXT_3);
		Widgets.textField(ui, search, headerRight - sw, wy + 14, sw, 22, Icon.SEARCH, "Search mods", "/");
		Draw.hline(g, wx + sideW + 1, wy + HEADER_H, ww - sideW - 1, Theme.DIVIDER);

		// grid
		int top = wy + HEADER_H + 1, bottom = wy + wh - 1;
		int cols = Math.max(1, (cw + GAP) / (CARD_MIN_W + GAP));
		int cardW = (cw - GAP * (cols - 1)) / cols;
		int rows = (list.size() + cols - 1) / cols;
		int content = rows * (CARD_H + GAP) - GAP + P * 2;
		int viewH = bottom - top;
		gridScrollTarget = clamp(gridScrollTarget, 0, Math.max(0, content - viewH));
		gridScroll = ui.anim.to(new Key("scroll", "grid"), gridScrollTarget, 18f);

		ui.scrollable("grid", wx + sideW, top, ww - sideW, viewH, a -> { gridScrollTarget -= (float) a * 36; lastScroll = System.currentTimeMillis(); });
		ui.pushClip(wx + sideW + 1, top, ww - sideW - 2, viewH);
		for (int i = 0; i < list.size(); i++) {
			int x = cx + (i % cols) * (cardW + GAP);
			int y = top + P + (i / cols) * (CARD_H + GAP) - Math.round(gridScroll);
			if (y + CARD_H < top || y > bottom) continue;
			card(ui, list.get(i), x, y, cardW);
		}
		if (list.isEmpty()) emptyState(ui, cx, top, cw, viewH);
		ui.popClip();
		// fade the top edge while scrolled
		if (gridScroll > 1) Draw.fadeDown(g, wx + sideW + 1, top, ww - sideW - 2, 10, Theme.glass(0xD00C0D11));
		Widgets.scrollbar(ui, "grid", wx + ww - 6, top + 4, viewH - 8, gridScroll, content,
			ui.hover(wx + sideW, top, ww - sideW, viewH) || System.currentTimeMillis() - lastScroll < 800);
	}

	private void card(Ui ui, Module m, int x, int y, int w) {
		GuiGraphics g = ui.g;
		boolean hov = ui.clickable(new Key("card", m), x, y, w, CARD_H, (b, mx, my) -> {
			if (m.getSettings().isEmpty() && b == 0) m.toggle();
			else openSettings(m);
		});
		float h = ui.anim.of(new Key("card-h", m), hov, 20f);
		float on = ui.anim.of(new Key("card-on", m), m.isEnabled(), 16f);
		int lift = Math.round(h);
		int cy = y - lift;
		if (h > 0.01f) Draw.shadow(g, x, cy, w, CARD_H, false, 0.45f * h);
		Draw.round(g, x, cy, w, CARD_H, Theme.R_LG, Colors.lerp(Theme.glass(Theme.SURFACE), Theme.glass(Theme.SURFACE_HOVER), h));
		if (on > 0.01f) Draw.fadeDown(g, x + 1, cy + 1, w - 2, CARD_H / 2, Theme.accent(Math.round(0x10 * on)));
		int border = Colors.lerp(Colors.lerp(Theme.BORDER, Theme.BORDER_STRONG, h), Theme.accent(0x55), on * 0.8f);
		Draw.border(g, x, cy, w, CARD_H, Theme.R_LG, border);

		Widgets.iconTile(g, x + 12, cy + 12, 26, ModuleIcons.of(m), on);
		int textW = w - 46 - 44;
		Type.LABEL.draw(g, Type.LABEL.ellipsize(m.name, textW), x + 46, cy + 15, Theme.TEXT);
		String meta = m.category.title + (m.getSettings().isEmpty() ? "" : "  ·  " + m.getSettings().size() + " options");
		String shownMeta = Type.CAPTION.ellipsize(meta, textW - (m.keybind >= 0 ? 24 : 0));
		Type.CAPTION.draw(g, shownMeta, x + 46, cy + 27, Theme.TEXT_3);
		if (m.keybind >= 0) Widgets.kbd(g, x + 46 + Type.CAPTION.width(shownMeta) + 5, cy + 24, keyName(m.keybind), false);
		Type.BODY.draw(g, Type.BODY.ellipsize(m.description, w - 24 - (h > 0.5f ? 14 : 0)), x + 12, cy + 49, Theme.TEXT_2);
		if (h > 0.01f && !m.getSettings().isEmpty()) {
			Icon.CHEVRON_RIGHT.draw(g, x + w - 20, cy + 47, 10, Colors.fade(Theme.TEXT_3, h));
		}
		Widgets.toggle(ui, new Key("toggle", m), x + w - 12 - Widgets.TOGGLE_W, cy + 14, m.isEnabled(), m::toggle);
	}

	private void emptyState(Ui ui, int x, int top, int w, int h) {
		GuiGraphics g = ui.g;
		int cy = top + h / 2 - 26;
		Draw.card(g, x + w / 2 - 16, cy, 32, 32, Theme.R_LG, Theme.glass(Theme.SURFACE), Theme.BORDER);
		Icon.SEARCH.center(g, x + w / 2f - 16, cy, 32, 32, 12, Theme.TEXT_3);
		Type.LABEL.centered(g, "No mods found", x + w / 2f, cy + 42, Theme.TEXT);
		String hint = search.text.isEmpty() ? "Nothing in this list yet" : "No results for “" + search.text + "”";
		Type.BODY.centered(g, Type.BODY.ellipsize(hint, w - 20), x + w / 2f, cy + 55, Theme.TEXT_3);
		if (!search.text.isEmpty()) {
			Widgets.button(ui, "clear-search", x + w / 2 - 40, cy + 70, 80, 22, Icon.X, "Clear", Widgets.Variant.SECONDARY, () -> search.set(""));
		}
	}

	// ================================================================== settings view

	private void detailView(Ui ui, Module m) {
		GuiGraphics g = ui.g;
		float t = ui.anim.to(new Key("view", "detail"), 1f, 14f);
		int slide = Math.round((1 - t) * 14);
		int cx = wx + sideW + P + slide, cw = ww - sideW - P * 2;

		// header
		Widgets.button(ui, "back", cx, wy + 14, 22, 22, Icon.CHEVRON_LEFT, "", Widgets.Variant.SECONDARY, this::closeSettings);
		Widgets.tooltip(ui, "back", ui.hover(cx, wy + 14, 22, 22), "Back  ·  Esc");
		Widgets.iconTile(g, cx + 30, wy + 12, 26, ModuleIcons.of(m), ui.anim.of(new Key("detail-on", m), m.isEnabled()));
		int right = cx + cw;
		Widgets.toggle(ui, new Key("detail-toggle", m), right - Widgets.TOGGLE_W, wy + 19, m.isEnabled(), m::toggle);
		int resetW = 62;
		boolean hasReset = !m.getSettings().isEmpty();
		if (hasReset) {
			Widgets.button(ui, "reset", right - Widgets.TOGGLE_W - 10 - resetW, wy + 14, resetW, 22, Icon.ROTATE_CCW, "Reset", Widgets.Variant.GHOST, () -> reset(m));
		}
		int titleW = right - (hasReset ? Widgets.TOGGLE_W + resetW + 16 : Widgets.TOGGLE_W + 8) - (cx + 64);
		Type.HEADING.draw(g, Type.HEADING.ellipsize(m.name, titleW), cx + 64, wy + 15, Theme.TEXT);
		Type.CAPTION.draw(g, Type.CAPTION.ellipsize(m.description, titleW), cx + 64, wy + 31, Theme.TEXT_3);
		Draw.hline(g, wx + sideW + 1, wy + HEADER_H, ww - sideW - 1, Theme.DIVIDER);

		// body
		int top = wy + HEADER_H + 1, bottom = wy + wh - 1, viewH = bottom - top;
		ui.scrollable("detail", wx + sideW, top, ww - sideW, viewH, a -> { detailScrollTarget -= (float) a * 30; lastScroll = System.currentTimeMillis(); });
		detailScroll = ui.anim.to(new Key("scroll", "detail"), detailScrollTarget, 18f);
		ui.pushClip(wx + sideW + 1, top, ww - sideW - 2, viewH);
		int y = top + P - Math.round(detailScroll);
		int start = y;

		List<Setting<?>> general = new ArrayList<>(), colors = new ArrayList<>();
		SliderSetting scale = m instanceof HudModule h ? h.scale : null;
		for (Setting<?> s : m.getSettings()) {
			if (!s.isVisible() || s == scale) continue;
			(s instanceof ColorSetting ? colors : general).add(s);
		}
		if (m.hasEditor()) y = editorSection(ui, m, cx, y, cw);
		if (!general.isEmpty()) y = section(ui, "General", general, cx, y, cw);
		if (!colors.isEmpty()) y = section(ui, "Appearance", colors, cx, y, cw);
		if (m instanceof HudModule h) y = layoutSection(ui, h, cx, y, cw);
		y = keybindSection(ui, m, cx, y, cw);
		if (m.getSettings().isEmpty()) {
			Draw.card(g, cx, y, cw, 44, Theme.R_LG, Theme.glass(Theme.SURFACE), Theme.BORDER);
			Icon.INFO.draw(g, cx + 12, y + 17, 10, Theme.TEXT_3);
			Type.BODY.middle(g, "This mod has no options. Use the switch to turn it on or off.", cx + 28, y, 44, Theme.TEXT_2);
			y += 44 + P;
		}
		int content = y - start + P;
		ui.popClip();
		detailScrollTarget = clamp(detailScrollTarget, 0, Math.max(0, content - viewH));
		if (detailScroll > 1) Draw.fadeDown(g, wx + sideW + 1, top, ww - sideW - 2, 10, Theme.glass(0xD00C0D11));
		Widgets.scrollbar(ui, "detail", wx + ww - 6, top + 4, viewH - 8, detailScroll, content,
			ui.hover(wx + sideW, top, ww - sideW, viewH) || System.currentTimeMillis() - lastScroll < 800);
	}

	private int section(Ui ui, String title, List<Setting<?>> settings, int x, int y, int w) {
		GuiGraphics g = ui.g;
		Widgets.sectionLabel(g, x + 2, y, title);
		y += 11;
		int h = 0;
		for (Setting<?> s : settings) h += rowHeight(s);
		Draw.card(g, x, y, w, h, Theme.R_LG, Theme.glass(Theme.SURFACE), Theme.BORDER);
		int ry = y;
		for (int i = 0; i < settings.size(); i++) {
			Setting<?> s = settings.get(i);
			if (i > 0) Draw.hline(g, x + 12, ry, w - 24, Theme.DIVIDER);
			row(ui, s, x, ry, w);
			ry += rowHeight(s);
		}
		return y + h + P;
	}

	private int rowHeight(Setting<?> s) {
		return s == expandedColor ? ROW_H + Widgets.PICKER_H : ROW_H;
	}

	private void row(Ui ui, Setting<?> s, int x, int y, int w) {
		GuiGraphics g = ui.g;
		int right = x + w - 12;
		int labelMax = w / 2 - 12;
		Type.BODY.middle(g, Type.BODY.ellipsize(s.name, labelMax), x + 12, y, ROW_H, Theme.TEXT);
		if (s instanceof BoolSetting b) {
			Widgets.toggle(ui, b, right - Widgets.TOGGLE_W, y + (ROW_H - Widgets.TOGGLE_H) / 2, b.on(), b::toggle);
		} else if (s instanceof SliderSetting sl) {
			int vw = 40;
			int tw = Math.min(160, w - labelMax - vw - 40);
			Widgets.slider(ui, sl, right - vw - tw, y + (ROW_H - 14) / 2, tw);
			Type.MONO.right(g, sl.display(), right, y + (ROW_H - Type.MONO.cap()) / 2f, ui.active(sl) ? Theme.TEXT : Theme.TEXT_2);
		} else if (s instanceof ModeSetting md) {
			modeControl(ui, md, right, y, w - labelMax - 36);
		} else if (s instanceof ColorSetting c) {
			boolean open = expandedColor == c;
			boolean hov = ui.clickable(new Key("color-row", c), x, y, w, ROW_H, (b, mx, my) -> expandedColor = open ? null : c);
			if (hov && !open) Draw.round(g, x + 1, y + 1, w - 2, ROW_H - 2, Theme.R_LG - 1, 0x06FFFFFF);
			(open ? Icon.CHEVRON_UP : Icon.CHEVRON_DOWN).draw(g, right - 10, y + (ROW_H - 10) / 2f, 10, hov || open ? Theme.TEXT_2 : Theme.TEXT_3);
			Widgets.swatch(g, right - 32, y + (ROW_H - 16) / 2, 16, c.color());
			String label = c.chroma ? "Chroma" : c.hex();
			Type.MONO.right(g, label, right - 40, y + (ROW_H - Type.MONO.cap()) / 2f, Theme.TEXT_2);
			if (open) {
				TextField hex = hexFields.computeIfAbsent(c, k -> new TextField(7, cp -> cp == '#' || Character.digit(cp, 16) >= 0)
					.onChange(txt -> {
						int rgb = Widgets.parseHex(txt);
						if (rgb >= 0) { k.set((k.get() & 0xFF000000) | rgb); k.chroma = false; }
					}));
				Widgets.colorPicker(ui, c, hex, x + 12, y + ROW_H, w - 24);
			}
		}
	}

	private void modeControl(Ui ui, ModeSetting md, int right, int y, int maxW) {
		float needed = 0;
		for (String o : md.modes) needed += Type.LABEL.width(o) + 16;
		int segW = Math.round(needed) + 4;
		if (md.modes.size() <= 3 && segW <= Math.min(maxW, 220)) {
			Widgets.segmented(ui, md, right - segW, y + (ROW_H - 20) / 2, segW, 20, md.modes, md.get(), md::set);
			return;
		}
		int w = Math.min(maxW, 130);
		int x = right - w, fy = y + (ROW_H - 20) / 2;
		boolean open = openSelect == md;
		Widgets.select(ui, md, x, fy, w, 20, md.get(), open, () -> openSelect = open ? null : md);
		if (open) Widgets.popover(ui, new Key("pop", md), x, fy + 24, w, md.modes, md.get(), md::set, () -> openSelect = null);
	}

	private int layoutSection(Ui ui, HudModule h, int x, int y, int w) {
		GuiGraphics g = ui.g;
		Widgets.sectionLabel(g, x + 2, y, "Layout");
		y += 11;
		Draw.card(g, x, y, w, ROW_H * 2, Theme.R_LG, Theme.glass(Theme.SURFACE), Theme.BORDER);
		row(ui, h.scale, x, y, w);
		int ry = y + ROW_H;
		Draw.hline(g, x + 12, ry, w - 24, Theme.DIVIDER);
		Type.BODY.middle(g, "Position", x + 12, ry, ROW_H, Theme.TEXT);
		int bw = Widgets.badge(g, x + 12 + Math.round(Type.BODY.width("Position")) + 8, ry + 10, h.custom ? "Custom" : "Auto", h.custom ? Theme.accent() : Theme.TEXT_2);
		int right = x + w - 12;
		Widgets.button(ui, "open-editor", right - 92, ry + 5, 92, 22, Icon.MOVE, "Open editor", Widgets.Variant.SECONDARY, this::openEditor);
		if (h.custom) {
			Widgets.button(ui, "reset-pos", right - 92 - 6 - 22, ry + 5, 22, 22, Icon.ROTATE_CCW, "", Widgets.Variant.GHOST, () -> {
				h.custom = false;
				Toasts.show(Icon.CHECK, "Position reset to auto layout");
			});
			Widgets.tooltip(ui, "reset-pos", ui.hover(right - 120, ry + 5, 22, 22), "Reset position");
		}
		return y + ROW_H * 2 + P;
	}

	private int editorSection(Ui ui, Module m, int x, int y, int w) {
		GuiGraphics g = ui.g;
		int h = 44;
		Draw.card(g, x, y, w, h, Theme.R_LG, Theme.glass(Theme.SURFACE), Theme.accent(0x50));
		Type.LABEL.draw(g, "Editor", x + 12, y + 12, Theme.TEXT);
		Type.CAPTION.draw(g, Type.CAPTION.ellipsize("Open the " + m.name + " editor", w - 140), x + 12, y + 25, Theme.TEXT_3);
		Widgets.button(ui, "open-editor-" + m.name, x + w - 12 - 100, y + 11, 100, 22, Icon.ARROW_RIGHT, "Open", Widgets.Variant.PRIMARY,
			() -> minecraft.setScreen(m.editor(this)));
		return y + h + P;
	}

	private static String keyName(int key) {
		return com.mojang.blaze3d.platform.InputConstants.Type.KEYSYM.getOrCreate(key).getDisplayName().getString();
	}

	private int keybindSection(Ui ui, Module m, int x, int y, int w) {
		GuiGraphics g = ui.g;
		Widgets.sectionLabel(g, x + 2, y, "Keybind");
		y += 11;
		Draw.card(g, x, y, w, ROW_H, Theme.R_LG, Theme.glass(Theme.SURFACE), Theme.BORDER);
		Type.BODY.middle(g, "Toggle key", x + 12, y, ROW_H, Theme.TEXT);
		int right = x + w - 12;
		boolean recording = binding == m;
		String label = recording ? "Press a key…" : m.keybind < 0 ? "None" : keyName(m.keybind);
		int bw = Math.max(70, Math.round(Type.LABEL.width(label)) + 20), bh = 20;
		int bx = right - bw, by = y + (ROW_H - bh) / 2;
		if (m.keybind >= 0 && !recording) {
			Widgets.button(ui, "key-clear", bx - 24, by, 20, 20, Icon.X, "", Widgets.Variant.GHOST, () -> m.keybind = -1);
			Widgets.tooltip(ui, "key-clear", ui.hover(bx - 24, by, 20, 20), "Remove key");
		}
		boolean hov = ui.clickable("key-bind", bx, by, bw, bh, (b, mx, my) -> binding = recording ? null : m);
		float t = ui.anim.of("key-bind-h", hov || recording, 20f);
		if (recording) Draw.stroke(g, bx - 2, by - 2, bw + 4, bh + 4, Theme.R_MD + 2, Theme.accent(0x40));
		Draw.card(g, bx, by, bw, bh, Theme.R_MD, Colors.lerp(Theme.FIELD, Theme.glass(Theme.SURFACE_HOVER), t * 0.6f),
			recording ? Theme.accent(0xC0) : Colors.lerp(Theme.BORDER, Theme.BORDER_STRONG, t));
		Type.LABEL.middle(g, label, bx + (bw - Type.LABEL.width(label)) / 2f, by, bh, recording ? Theme.accent() : m.keybind < 0 ? Theme.TEXT_3 : Theme.TEXT);
		y += ROW_H;
		Type.CAPTION.draw(g, "Esc cancels  ·  Backspace removes the key", x + 2, y + 6, Theme.TEXT_4);
		return y + 14 + P;
	}

	private void reset(Module m) {
		for (Setting<?> s : m.getSettings()) s.reset();
		if (m instanceof HudModule h) h.resetPosition();
		expandedColor = null;
		Toasts.show(Icon.ROTATE_CCW, m.name + " restored to defaults");
	}

	private static float clamp(float v, float min, float max) { return Math.max(min, Math.min(max, v)); }

	// ================================================================== keyboard

	@Override
	public boolean keyPressed(KeyEvent e) {
		if (binding != null) {
			int k = e.key();
			if (k == GLFW.GLFW_KEY_BACKSPACE || k == GLFW.GLFW_KEY_DELETE) binding.keybind = -1;
			else if (k != GLFW.GLFW_KEY_ESCAPE && k != GLFW.GLFW_KEY_UNKNOWN) {
				binding.keybind = k;
				Toasts.show(Icon.KEYBOARD, binding.name + " → " + keyName(k));
			}
			binding = null;
			return true;
		}
		if (ui.keyPressed(e)) return true;
		if (e.key() == GLFW.GLFW_KEY_ESCAPE) {
			if (ui.hasOverlay()) { ui.dismissOverlay(); return true; }
			if (expandedColor != null) { expandedColor = null; return true; }
			if (detail != null) { closeSettings(); return true; }
			onClose();
			return true;
		}
		if (detail == null && (e.key() == GLFW.GLFW_KEY_SLASH || (e.key() == GLFW.GLFW_KEY_F && e.hasControlDown()))) {
			ui.focus(search);
			swallowSlash = e.key() == GLFW.GLFW_KEY_SLASH;
			return true;
		}
		if (VisualPvP.menuKey.matches(e)) {
			onClose();
			return true;
		}
		return super.keyPressed(e);
	}

	@Override
	public boolean charTyped(CharacterEvent e) {
		if (swallowSlash) {
			swallowSlash = false;
			if (e.codepoint() == '/') return true;
		}
		if (ui.charTyped(e)) return true;
		// start typing anywhere in the grid to search
		if (detail == null && ui.focus() == null && Character.isLetterOrDigit(e.codepoint())) {
			ui.focus(search);
			return ui.charTyped(e);
		}
		return false;
	}
}
