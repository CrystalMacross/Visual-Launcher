package net.visualpvp.gui;

import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.CharacterEvent;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.network.chat.Component;
import net.minecraft.util.Util;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.visual.StylesModule;
import net.visualpvp.styles.StyleCategory;
import net.visualpvp.styles.StyleManager;
import net.visualpvp.styles.StylePreviews;
import net.visualpvp.ui.*;
import org.jspecify.annotations.Nullable;
import org.lwjgl.glfw.GLFW;

import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

/**
 * Style archive: categories on the left, a grid of style cards in the middle, an inspector on the
 * right and the loadout across the top. Pixel font, dark navy/purple palette.
 */
public class StylesScreen extends UiScreen {
	private record Key(Object a, Object b) {}

	// palette
	private static final int BG = 0xFF100E1A, PANEL = 0xFF14111F, CARD = 0xFF1C1830, CARD_HOVER = 0xFF241F3C,
		ROW_SEL = 0xFF221D36, LINE = 0xFF2A2540, TEXT = 0xFFE2DFF0, DIM = 0xFF8E89A8, FAINT = 0xFF5D5875,
		GREEN = 0xFF3DD68C, BUTTON = 0xFF1C1830, BUTTON_HOVER = 0xFF272140;

	private static final int TOP = 28, BOTTOM = 20;

	private final @Nullable Screen parent;
	private StyleCategory category = StyleCategory.values()[0];
	private boolean extrasTab, themesTab, favoritesOnly;
	private final TextField search = new TextField(24, cp -> true);
	private @Nullable String hovered, zoomed;
	private float scroll, scrollTarget;
	private boolean presetsOpen;

	public StylesScreen(@Nullable Screen parent) {
		super(Component.literal("Styles"));
		this.parent = parent;
		StyleManager.refresh();
		search.onChange(s -> scrollTarget = 0);
	}

	@Override
	protected float entranceScale() { return 1f; }

	@Override
	public void onClose() {
		StylePreviews.clear();
		minecraft.setScreen(parent);
	}

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float delta) {
		g.fill(0, 0, width, height, BG);
	}

	@Override
	public void onFilesDrop(List<Path> files) {
		int n = StyleManager.importFiles(files);
		StylePreviews.clear();
		Toasts.show(n > 0 ? Icon.CHECK : Icon.INFO, n > 0 ? n + (n == 1 ? " pack uploaded" : " packs uploaded") : "Only .zip files can be uploaded");
	}

	// ================================================================== text helpers (pixel font)

	private Font f() { return font; }

	private void text(GuiGraphics g, String s, int x, int y, int color) { g.drawString(font, s, x, y, color, false); }

	private void textRight(GuiGraphics g, String s, int right, int y, int color) { text(g, s, right - font.width(s), y, color); }

	private void textCenter(GuiGraphics g, String s, int cx, int y, int color) { text(g, s, cx - font.width(s) / 2, y, color); }

	private String fit(String s, int max) {
		if (font.width(s) <= max) return s;
		while (s.length() > 1 && font.width(s + "..") > max) s = s.substring(0, s.length() - 1);
		return s + "..";
	}

	/** Uppercase tab with an accent underline when active. */
	private boolean tab(Ui ui, Object id, String label, int x, int y, boolean active, Runnable action) {
		int w = font.width(label);
		boolean hov = ui.clickable(id, x - 2, y - 2, w + 4, 13, (b, mx, my) -> action.run());
		text(ui.g, label, x, y, active ? Theme.accent() : hov ? TEXT : DIM);
		if (active) Draw.rect(ui.g, x, y + 10, w, 2, Theme.accent());
		return hov;
	}

	/** Flat pixel-font button. */
	private void button(Ui ui, Object id, String label, int x, int y, int w, int h, int bg, int fg, Runnable action) {
		boolean hov = ui.clickable(id, x, y, w, h, (b, mx, my) -> action.run());
		Draw.rect(ui.g, x, y, w, h, hov ? Colors.shade(bg, 0.12f) : bg);
		ui.g.renderOutline(x, y, w, h, hov ? Theme.accent(0x90) : LINE);
		textCenter(ui.g, label, x + w / 2, y + (h - 8) / 2, fg);
	}

	// ================================================================== layout

	@Override
	protected void build(Ui ui) {
		GuiGraphics g = ui.g;
		hovered = null;
		int tabs = font.width("COLLECTIONS") + font.width("EXTRAS") + 26;
		int side = Math.max(tabs, Math.min(150, Math.round(width * 0.24f)));
		int inspectorMin = font.width("INSPECTOR") + font.width("THEMES") + 30;
		int inspector = width >= 400 ? Math.max(inspectorMin, Math.min(170, Math.round(width * 0.24f))) : 0;

		topBar(ui);
		Draw.hline(g, 0, TOP, width, LINE);
		Draw.rect(g, 0, TOP + 1, side, height - TOP - BOTTOM - 1, PANEL);
		Draw.vline(g, side, TOP + 1, height - TOP - BOTTOM - 1, LINE);
		sidebar(ui, 0, TOP + 1, side, height - TOP - BOTTOM - 1);
		if (inspector > 0) {
			Draw.rect(g, width - inspector, TOP + 1, inspector, height - TOP - BOTTOM - 1, PANEL);
			Draw.vline(g, width - inspector - 1, TOP + 1, height - TOP - BOTTOM - 1, LINE);
			inspector(ui, width - inspector, TOP + 1, inspector, height - TOP - BOTTOM - 1);
		}
		center(ui, side + 1, TOP + 1, width - side - inspector - 2, height - TOP - BOTTOM - 1);
		Draw.hline(g, 0, height - BOTTOM - 1, width, LINE);
		bottomBar(ui);
		if (zoomed != null) zoom(ui);
	}

	// ------------------------------------------------------------------ top: logo + loadout

	private void topBar(Ui ui) {
		GuiGraphics g = ui.g;
		Widgets.logo(g, 6, 6, 16);
		text(g, "3434", 27, 6, TEXT);
		text(g, "STYLE ARCHIVE", 27, 16, DIM);

		StyleCategory[] cats = StyleCategory.values();
		int slot = 18, gap = 3;
		int total = cats.length * slot + (cats.length - 1) * gap;
		int x0 = Math.max(110, (width - total) / 2);
		text(g, "LOADOUT", x0 + (total - font.width("LOADOUT")) / 2, 1, FAINT);
		for (int i = 0; i < cats.length; i++) {
			StyleCategory c = cats[i];
			int x = x0 + i * (slot + gap), y = 9;
			boolean hov = ui.clickable(new Key("loadout", c), x, y, slot, slot, (b, mx, my) -> select(c));
			if (hov) Draw.rect(g, x, y, slot, slot, CARD_HOVER);
			StylePreviews.draw(g, c, StyleManager.selected(c), x + 1, y + 1, 16);
			if (c == category && !extrasTab) Draw.rect(g, x + 2, y + slot + 0, slot - 4, 1, Theme.accent());
			if (hov) Widgets.tooltip(ui, new Key("loadout-tip", c), true, c.title + ": " + StyleManager.displayName(StyleManager.selected(c)));
		}
	}

	private void select(StyleCategory c) {
		category = c;
		extrasTab = false;
		scroll = scrollTarget = 0;
	}

	// ------------------------------------------------------------------ left: collections / extras

	private void sidebar(Ui ui, int x, int y, int w, int h) {
		GuiGraphics g = ui.g;
		tab(ui, "tab-collections", "COLLECTIONS", x + 8, y + 7, !extrasTab, () -> extrasTab = false);
		tab(ui, "tab-extras", "EXTRAS", x + w - 8 - font.width("EXTRAS"), y + 7, extrasTab, () -> extrasTab = true);
		int ry = y + 24;
		if (extrasTab) {
			extras(ui, x, ry, w, y + h - ry);
			return;
		}
		StyleCategory[] cats = StyleCategory.values();
		int rowH = Math.max(14, Math.min(19, (y + h - ry - 4) / cats.length));
		for (StyleCategory c : cats) {
			boolean sel = c == category;
			boolean hov = ui.clickable(new Key("cat", c), x + 2, ry, w - 4, rowH, (b, mx, my) -> select(c));
			if (sel) {
				Draw.rect(g, x + 2, ry, w - 4, rowH, ROW_SEL);
				Draw.rect(g, x + 2, ry + 2, 2, rowH - 4, Theme.accent());
			} else if (hov) {
				Draw.rect(g, x + 2, ry, w - 4, rowH, 0x10FFFFFF);
			}
			g.renderItem(new net.minecraft.world.item.ItemStack(c.icon), x + 7, ry + (rowH - 16) / 2);
			text(g, fit(c.title, w - 50), x + 27, ry + (rowH - 8) / 2, sel ? TEXT : hov ? TEXT : 0xFFC9C5DA);
			String n = String.valueOf(StyleManager.styles(c).size());
			textRight(g, n, x + w - 8, ry + (rowH - 8) / 2, sel ? Theme.accent() : DIM);
			ry += rowH;
		}
	}

	/** Extras tab: the uploaded packs. */
	private void extras(Ui ui, int x, int y, int w, int h) {
		GuiGraphics g = ui.g;
		text(g, "PACKS", x + 8, y, Theme.accent());
		Draw.hline(g, x + 8 + font.width("PACKS") + 4, y + 4, w - 20 - font.width("PACKS"), LINE);
		int ry = y + 14;
		if (StyleManager.packs().isEmpty()) {
			text(g, "No packs yet", x + 8, ry, DIM);
			text(g, fit("Drop .zip files here", w - 12), x + 8, ry + 11, FAINT);
			return;
		}
		for (StyleManager.StylePack p : StyleManager.packs()) {
			if (ry > y + h - 14) break;
			text(g, fit(p.name(), w - 30), x + 8, ry, TEXT);
			int bx = x + w - 18;
			boolean hov = ui.clickable(new Key("del", p.fileName()), bx - 2, ry - 2, 12, 12, (b, mx, my) -> {
				StyleManager.delete(p);
				StylePreviews.clear();
				Toasts.show(Icon.X, p.name() + " removed");
			});
			text(g, "x", bx + 1, ry, hov ? Theme.DANGER : FAINT);
			ry += 12;
		}
	}

	// ------------------------------------------------------------------ middle: style grid

	private List<String> visibleStyles() {
		String q = search.text.toLowerCase(Locale.ROOT).trim();
		List<String> list = new ArrayList<>();
		for (String s : StyleManager.styles(category)) {
			if (favoritesOnly && !StyleManager.isFavorite(category, s)) continue;
			if (!q.isEmpty() && !StyleManager.displayName(s).toLowerCase(Locale.ROOT).contains(q)) continue;
			list.add(s);
		}
		return list;
	}

	private void center(Ui ui, int x, int y, int w, int h) {
		GuiGraphics g = ui.g;
		int p = 10;
		String active = StyleManager.displayName(StyleManager.selected(category));
		int count = StyleManager.styles(category).size();
		text(g, category.title, x + p, y + 7, TEXT);
		text(g, fit(count + (count == 1 ? " style" : " styles") + " - " + active, w / 2), x + p, y + 18, DIM);

		// filters (right) and search (middle)
		String favLabel = "★ Favorites " + StyleManager.favoriteCount(category);
		int fx = x + w - p - font.width(favLabel);
		tab(ui, "fav", favLabel, fx, y + 7, favoritesOnly, () -> { favoritesOnly = true; scrollTarget = 0; });
		tab(ui, "all", "All", fx - 10 - font.width("All"), y + 7, !favoritesOnly, () -> { favoritesOnly = false; scrollTarget = 0; });
		int sw = Math.min(120, w / 2 - 20);
		Widgets.textField(ui, search, x + w - p - sw, y + 18, sw, 14, Icon.SEARCH, "Search", null);

		int sy = y + 38;
		String section = category.title.toUpperCase(Locale.ROOT) + (category.title.endsWith("s") ? "" : "S");
		text(g, section, x + p, sy, Theme.accent());
		Draw.hline(g, x + p + font.width(section) + 6, sy + 4, w - p * 2 - font.width(section) - 6, LINE);

		// grid
		int top = sy + 13, bottom = y + h - 4;
		int cw = w - p * 2;
		int cols = Math.max(2, Math.min(4, (cw + 6) / 76));
		int gap = 6;
		int cardW = (cw - gap * (cols - 1)) / cols;
		int prevH = Math.round(cardW * 0.72f);
		int cellH = prevH + 14;
		List<String> list = visibleStyles();
		int rows = (list.size() + cols - 1) / cols;
		int content = rows * (cellH + gap);
		scrollTarget = Math.max(0, Math.min(Math.max(0, content - (bottom - top)), scrollTarget));
		scroll = ui.anim.to("grid-scroll", scrollTarget, 18f);
		ui.scrollable("grid", x, top, w, bottom - top, a -> scrollTarget -= (float) a * 30);
		ui.pushClip(x, top, w, bottom - top);
		String applied = StyleManager.selected(category);
		for (int i = 0; i < list.size(); i++) {
			String style = list.get(i);
			int cx = x + p + (i % cols) * (cardW + gap);
			int cy = top + (i / cols) * (cellH + gap) - Math.round(scroll);
			if (cy + cellH < top || cy > bottom) continue;
			card(ui, style, cx, cy, cardW, prevH, style.equals(applied));
		}
		if (list.isEmpty()) {
			textCenter(g, favoritesOnly ? "No favorites yet" : "No styles found", x + w / 2, top + 20, DIM);
		}
		ui.popClip();
		// scrollbar
		if (content > bottom - top) {
			int barH = Math.max(14, (bottom - top) * (bottom - top) / content);
			int barY = top + Math.round((bottom - top - barH) * (scroll / (content - (bottom - top))));
			Draw.rect(g, x + w - 3, barY, 2, barH, Theme.accent(0xA0));
		}
	}

	private void card(Ui ui, String style, int x, int y, int w, int prevH, boolean active) {
		GuiGraphics g = ui.g;
		boolean hov = ui.clickable(new Key("card", style), x, y, w, prevH + 14, (b, mx, my) -> {
			if (b == 1) zoomed = style;
			else apply(style);
		});
		if (hov) hovered = style;
		Draw.rect(g, x, y, w, prevH, hov ? CARD_HOVER : CARD);
		if (active) {
			g.renderOutline(x, y, w, prevH, Theme.accent());
			g.renderOutline(x + 1, y + 1, w - 2, prevH - 2, Theme.accent(0x60));
		} else if (hov) {
			g.renderOutline(x, y, w, prevH, Theme.accent(0x70));
		}
		boolean vanilla = StyleManager.DEFAULT.equals(style);
		int size = vanilla ? Math.min(20, prevH / 3) : Math.min(prevH - 10, w - 14);
		int py = vanilla ? y + prevH / 2 - size + 2 : y + (prevH - size) / 2;
		StylePreviews.draw(g, category, style, x + (w - size) / 2, py, size);
		if (vanilla) textCenter(g, "Vanilla", x + w / 2, py + size + 3, DIM);
		if (active) Draw.rect(g, x + 4, y + 4, 3, 3, GREEN);
		if (!vanilla && StyleManager.pack(style).map(StyleManager.StylePack::isNew).orElse(false)) {
			int bw = font.width("NEW") + 4;
			Draw.rect(g, x + 3, y + 3, bw, 9, Theme.accent());
			text(g, "NEW", x + 5, y + 4, 0xFFFFFFFF);
		}
		if (StyleManager.isFavorite(category, style)) textRight(g, "★", x + w - 3, y + 3, 0xFFF5C542);
		textCenter(g, fit(StyleManager.displayName(style), w), x + w / 2, y + prevH + 4, active ? Theme.accent() : hov ? TEXT : 0xFFC9C5DA);
	}

	private void apply(String style) {
		StyleManager.select(category, style);
		StylesModule module = VisualPvP.get(StylesModule.class);
		if (!module.isEnabled()) module.restoreEnabled(true);
		int files = StyleManager.apply(true);
		Toasts.show(Icon.CHECK, category.title + ": " + StyleManager.displayName(style) + (files == 0 && !StyleManager.DEFAULT.equals(style) ? " (no files)" : ""));
	}

	// ------------------------------------------------------------------ right: inspector / themes

	private void inspector(Ui ui, int x, int y, int w, int h) {
		GuiGraphics g = ui.g;
		int p = 8;
		tab(ui, "tab-inspector", "INSPECTOR", x + p, y + 7, !themesTab, () -> themesTab = false);
		tab(ui, "tab-themes", "THEMES", x + p + font.width("INSPECTOR") + 12, y + 7, themesTab, () -> themesTab = true);
		if (themesTab) {
			themes(ui, x + p, y + 26, w - p * 2);
			return;
		}
		String style = hovered != null ? hovered : StyleManager.selected(category);
		int box = w - p * 2;
		int by = y + 24;
		int boxH = Math.min(box, h - 110);
		Draw.rect(g, x + p, by, box, boxH, CARD);
		g.renderOutline(x + p, by, box, boxH, Theme.accent());
		boolean vanilla = StyleManager.DEFAULT.equals(style);
		int size = vanilla ? Math.min(24, boxH / 3) : Math.min(boxH - 16, box - 16);
		int py = vanilla ? by + boxH / 2 - size + 4 : by + (boxH - size) / 2;
		StylePreviews.draw(g, category, style, x + p + (box - size) / 2, py, size);
		if (vanilla) textCenter(g, "Vanilla", x + w / 2, py + size + 3, DIM);

		int iy = by + boxH + 8;
		boolean active = style.equals(StyleManager.selected(category));
		int nx = x + p;
		if (active) {
			int bw = font.width("ACTIVE") + 6;
			Draw.rect(g, nx, iy - 1, bw, 11, 0x333DD68C);
			text(g, "ACTIVE", nx + 3, iy + 1, GREEN);
			nx += bw + 5;
		}
		text(g, fit(StyleManager.displayName(style), x + w - p - nx), nx, iy + 1, TEXT);
		String desc = vanilla ? "Default look" : StyleManager.pack(style)
			.map(pk -> pk.counts().getOrDefault(category, 0) + " files from " + pk.fileName()).orElse("");
		text(g, fit(desc, box), x + p, iy + 14, DIM);

		int hy = y + h - 34;
		textCenter(g, fit("Left-click a style to apply", box), x + w / 2, hy, FAINT);
		String target = hovered != null ? hovered : StyleManager.selected(category);
		int half = (box - 6) / 2;
		button(ui, "zoom", "ZOOM", x + p, hy + 12, half, 14, BUTTON, DIM, () -> zoomed = target);
		boolean fav = StyleManager.isFavorite(category, target);
		button(ui, "favorite", fav ? "★ FAVORITE" : "FAVORITE", x + p + half + 6, hy + 12, box - half - 6, 14, BUTTON,
			fav ? 0xFFF5C542 : DIM, () -> StyleManager.toggleFavorite(category, target));
	}

	private void themes(Ui ui, int x, int y, int w) {
		GuiGraphics g = ui.g;
		text(g, "ACCENT", x, y, DIM);
		int[] colors = {0xFF8B5CF6, 0xFF6366F1, 0xFF3B82F6, 0xFF06B6D4, 0xFF10B981, 0xFFF59E0B, 0xFFEF4444, 0xFFEC4899};
		int s = 16, gap = 5, cols = Math.max(1, (w + gap) / (s + gap));
		for (int i = 0; i < colors.length; i++) {
			int c = colors[i];
			int sx = x + (i % cols) * (s + gap), sy = y + 12 + (i / cols) * (s + gap);
			boolean hov = ui.clickable(new Key("theme", i), sx, sy, s, s, (b, mx, my) -> VisualPvP.theme().accent.set(c));
			Draw.rect(g, sx, sy, s, s, c);
			if ((VisualPvP.theme().accent.get() | 0xFF000000) == c) g.renderOutline(sx - 2, sy - 2, s + 4, s + 4, 0xFFFFFFFF);
			else if (hov) g.renderOutline(sx - 1, sy - 1, s + 2, s + 2, 0x80FFFFFF);
		}
	}

	// ------------------------------------------------------------------ bottom bar

	private void bottomBar(Ui ui) {
		GuiGraphics g = ui.g;
		int y = height - BOTTOM + 3, h = BOTTOM - 6;
		int x = 6;
		int uw = font.width("UPLOAD") + 14;
		button(ui, "upload", "UPLOAD", x, y, uw, h, BUTTON, TEXT, () -> Util.getPlatform().openPath(StyleManager.folder()));
		Widgets.tooltip(ui, "upload-tip", ui.hover(x, y, uw, h), "Opens the styles folder - or drop .zip files on this window");
		x += uw + 4;
		int pw = font.width("PRESETS") + 14;
		int px = x;
		button(ui, "presets", "PRESETS", x, y, pw, h, presetsOpen ? BUTTON_HOVER : BUTTON, TEXT, () -> presetsOpen = !presetsOpen);
		x += pw + 4;
		int rw = font.width("RESET") + 14;
		button(ui, "reset", "RESET", x, y, rw, h, BUTTON, TEXT, () -> {
			StyleManager.resetAll();
			StyleManager.apply(VisualPvP.get(StylesModule.class).isEnabled());
			Toasts.show(Icon.ROTATE_CCW, "All styles reset to vanilla");
		});
		x += rw + 8;

		String key = VisualPvP.menuKey.getTranslatedKeyMessage().getString();
		String open = "OPEN: " + key;
		int ow = font.width(open) + 12;
		Draw.rect(g, width - ow - 6, y, ow, h, BUTTON);
		g.renderOutline(width - ow - 6, y, ow, h, LINE);
		textCenter(g, open, width - 6 - ow / 2, y + (h - 8) / 2, DIM);

		String hint = "LEFT-CLICK SELECT  ·  RIGHT-CLICK ZOOM";
		int hx = (x + width - ow - 6) / 2;
		if (font.width(hint) < width - ow - 12 - x) textCenter(g, hint, hx, y + (h - 8) / 2, FAINT);

		if (presetsOpen) presetsPopover(ui, px, y);
	}

	private void presetsPopover(Ui ui, int x, int bottomY) {
		List<String> names = new ArrayList<>(StyleManager.presets());
		int w = 130, rowH = 14;
		int h = (names.size() + 1) * rowH + 6;
		int y = bottomY - h - 4;
		ui.overlay(new int[]{x, y, w, h}, () -> {
			GuiGraphics g = ui.g;
			Draw.rect(g, x, y, w, h, PANEL);
			g.renderOutline(x, y, w, h, Theme.accent(0x90));
			int ry = y + 3;
			boolean hov = ui.clickable("preset-save", x + 2, ry, w - 4, rowH, (b, mx, my) -> {
				String n = StyleManager.savePreset();
				Toasts.show(Icon.CHECK, n + " saved");
			});
			if (hov) Draw.rect(g, x + 2, ry, w - 4, rowH, CARD_HOVER);
			text(g, "+ Save current loadout", x + 6, ry + 3, Theme.accent());
			ry += rowH;
			for (String n : names) {
				boolean rh = ui.clickable(new Key("preset", n), x + 2, ry, w - 20, rowH, (b, mx, my) -> {
					StyleManager.loadPreset(n);
					StyleManager.apply(VisualPvP.get(StylesModule.class).isEnabled());
					presetsOpen = false;
					Toasts.show(Icon.CHECK, n + " loaded");
				});
				if (rh) Draw.rect(g, x + 2, ry, w - 4, rowH, CARD_HOVER);
				text(g, n, x + 6, ry + 3, TEXT);
				boolean dh = ui.clickable(new Key("preset-del", n), x + w - 16, ry, 14, rowH, (b, mx, my) -> StyleManager.deletePreset(n));
				text(g, "x", x + w - 11, ry + 3, dh ? Theme.DANGER : FAINT);
				ry += rowH;
			}
		}, () -> presetsOpen = false);
	}

	// ------------------------------------------------------------------ zoom overlay

	private void zoom(Ui ui) {
		String style = zoomed;
		int size = Math.min(width, height) - 90;
		int bw = size + 40, bh = size + 50;
		int x = (width - bw) / 2, y = (height - bh) / 2;
		ui.overlay(new int[]{0, 0, width, height}, () -> {
			GuiGraphics g = ui.g;
			g.fill(0, 0, width, height, 0xC0000000);
			Draw.rect(g, x, y, bw, bh, PANEL);
			g.renderOutline(x, y, bw, bh, Theme.accent());
			boolean vanilla = StyleManager.DEFAULT.equals(style);
			int s = vanilla ? size / 3 : size;
			StylePreviews.draw(g, category, style, x + (bw - s) / 2, y + 12 + (size - s) / 2, s);
			textCenter(g, StyleManager.displayName(style), x + bw / 2, y + bh - 26, TEXT);
			textCenter(g, "Click anywhere to close", x + bw / 2, y + bh - 14, FAINT);
			ui.clickable("zoom-close", 0, 0, width, height, (b, mx, my) -> zoomed = null);
		}, () -> zoomed = null);
	}

	// ------------------------------------------------------------------ keyboard

	@Override
	public boolean keyPressed(KeyEvent e) {
		if (e.key() == GLFW.GLFW_KEY_ESCAPE) {
			if (zoomed != null) { zoomed = null; return true; }
			if (ui.hasOverlay()) { ui.dismissOverlay(); return true; }
			if (ui.focused(search)) { ui.focus(null); return true; }
			onClose();
			return true;
		}
		return super.keyPressed(e);
	}

	@Override
	public boolean charTyped(CharacterEvent e) {
		if (ui.charTyped(e)) return true;
		if (ui.focus() == null && Character.isLetterOrDigit(e.codepoint())) {
			ui.focus(search);
			return ui.charTyped(e);
		}
		return false;
	}
}
