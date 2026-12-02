package net.visualpvp.gui;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.CharacterEvent;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.network.chat.Component;
import net.minecraft.util.Util;
import net.minecraft.world.item.ItemStack;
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
 * Styles editor in black and neon green: loadout bar, item list, style gallery and inspector.
 * The whole screen runs with a green accent so the shared widgets match.
 */
public class StylesScreen extends UiScreen {
	private record Key(Object a, Object b) {}

	// black & green palette
	private static final int GREEN = 0xFF39FF7A, GREEN_2 = 0xFF19C25A, BG = 0xFF050706, PANEL = 0xFF0A0E0C,
		CARD = 0xFF0E1411, CARD_HOVER = 0xFF121A16, EDGE = 0x1A39FF7A, EDGE_STRONG = 0x4039FF7A;

	private static final int M = 8, TOP_H = 40, BOTTOM_H = 30;

	private final @Nullable Screen parent;
	private StyleCategory category = StyleCategory.values()[0];
	private boolean packsTab, favoritesOnly;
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
	protected void init() {
		Theme.overrideAccent(GREEN, GREEN_2);
	}

	@Override
	public void removed() {
		Theme.clearAccentOverride();
		StylePreviews.clear();
	}

	@Override
	protected float entranceScale() { return 0.985f; }

	@Override
	public void onClose() {
		minecraft.setScreen(parent);
	}

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float delta) {
		g.fill(0, 0, width, height, BG);
		int big = Math.max(width, height);
		Draw.glow(g, Math.round(width * 0.1f), -big / 8, big / 2, 0x1A39FF7A);
		Draw.glow(g, Math.round(width * 0.95f), height + big / 10, big / 2, 0x1219C25A);
		Draw.dots(g, 0, 0, width, height, 0x0AFFFFFF);
	}

	@Override
	public void onFilesDrop(List<Path> files) {
		int n = StyleManager.importFiles(files);
		StylePreviews.clear();
		Toasts.show(n > 0 ? Icon.CHECK : Icon.INFO, n > 0 ? n + (n == 1 ? " pack uploaded" : " packs uploaded") : "Only .zip files can be uploaded");
	}

	/** Rounded glass panel with a faint green edge. */
	private static void panel(GuiGraphics g, int x, int y, int w, int h) {
		Draw.shadow(g, x, y, w, h, false, 0.5f);
		Draw.round(g, x, y, w, h, Theme.R_LG + 2, Theme.glass(PANEL));
		Draw.border(g, x, y, w, h, Theme.R_LG + 2, EDGE);
	}

	// ================================================================== layout

	@Override
	protected void build(Ui ui) {
		hovered = null;
		int side = Math.max(118, Math.min(160, Math.round(width * 0.24f)));
		int inspector = width >= 420 ? Math.max(120, Math.min(180, Math.round(width * 0.26f))) : 0;
		int top = TOP_H, bottom = height - BOTTOM_H;

		topBar(ui);
		panel(ui.g, M, top, side, bottom - top);
		sidebar(ui, M, top, side, bottom - top);
		int cx = M + side + M, cw = width - cx - M - (inspector > 0 ? inspector + M : 0);
		panel(ui.g, cx, top, cw, bottom - top);
		gallery(ui, cx, top, cw, bottom - top);
		if (inspector > 0) {
			int ix = width - M - inspector;
			panel(ui.g, ix, top, inspector, bottom - top);
			inspector(ui, ix, top, inspector, bottom - top);
		}
		bottomBar(ui, bottom);
		if (zoomed != null) zoom(ui);
	}

	// ------------------------------------------------------------------ top: brand + loadout

	private void topBar(Ui ui) {
		GuiGraphics g = ui.g;
		Widgets.logo(g, M, 10, 22);
		Type.HEADING.draw(g, "Styles", M + 30, 12, Theme.TEXT);
		Type.CAPTION.draw(g, "Texture loadout", M + 30, 25, Theme.TEXT_3);

		StyleCategory[] cats = StyleCategory.values();
		int slot = 22, gap = 4;
		int barW = cats.length * slot + (cats.length - 1) * gap + 12;
		int bx = Math.max(M + 110, (width - barW) / 2), by = 8;
		Draw.round(g, bx, by, barW, slot + 8, Theme.R_LG + 2, Theme.glass(PANEL));
		Draw.border(g, bx, by, barW, slot + 8, Theme.R_LG + 2, EDGE);
		for (int i = 0; i < cats.length; i++) {
			StyleCategory c = cats[i];
			int x = bx + 6 + i * (slot + gap), y = by + 4;
			boolean sel = c == category && !packsTab;
			boolean hov = ui.clickable(new Key("loadout", c), x, y, slot, slot, (b, mx, my) -> select(c));
			float t = ui.anim.of(new Key("loadout-h", c), hov || sel, 20f);
			if (t > 0.01f) Draw.round(g, x, y, slot, slot, Theme.R_MD, Colors.fade(0x2239FF7A, t));
			if (sel) Draw.border(g, x, y, slot, slot, Theme.R_MD, EDGE_STRONG);
			StylePreviews.draw(g, c, StyleManager.selected(c), x + 3, y + 3, 16);
			if (!StyleManager.DEFAULT.equals(StyleManager.selected(c))) Draw.circle(g, x + slot - 3, y + 3, 1.6f, GREEN);
			if (hov) Widgets.tooltip(ui, new Key("loadout-tip", c), true, c.title + "  ·  " + StyleManager.displayName(StyleManager.selected(c)));
		}

		int sw = Math.min(150, Math.max(90, width - (bx + barW) - M * 2 - 4));
		if (bx + barW + M + 90 < width - M) {
			Widgets.textField(ui, search, width - M - sw, 13, sw, 20, Icon.SEARCH, "Search styles", null);
		}
	}

	private void select(StyleCategory c) {
		category = c;
		packsTab = false;
		scroll = scrollTarget = 0;
	}

	// ------------------------------------------------------------------ left: items / packs

	private void sidebar(Ui ui, int x, int y, int w, int h) {
		GuiGraphics g = ui.g;
		Widgets.segmented(ui, "side-tabs", x + 8, y + 8, w - 16, 20, List.of("Items", "Packs"), packsTab ? "Packs" : "Items",
			v -> packsTab = v.equals("Packs"));
		int ry = y + 36;
		if (packsTab) {
			packs(ui, x, ry, w, y + h - ry);
			return;
		}
		StyleCategory[] cats = StyleCategory.values();
		int rowH = Math.max(12, Math.min(24, (y + h - ry - 6) / cats.length));
		float iconScale = rowH >= 20 ? 1f : (rowH - 4) / 16f;
		for (StyleCategory c : cats) {
			boolean sel = c == category;
			boolean hov = ui.clickable(new Key("cat", c), x + 6, ry, w - 12, rowH - 2, (b, mx, my) -> select(c));
			float t = ui.anim.of(new Key("cat-h", c), hov, 22f), s = ui.anim.of(new Key("cat-s", c), sel, 18f);
			if (s > 0.01f) {
				Draw.round(g, x + 6, ry, w - 12, rowH - 2, Theme.R_MD, Colors.fade(0x1E39FF7A, s));
				Draw.border(g, x + 6, ry, w - 12, rowH - 2, Theme.R_MD, Colors.fade(EDGE_STRONG, s));
			} else if (t > 0.01f) {
				Draw.round(g, x + 6, ry, w - 12, rowH - 2, Theme.R_MD, Colors.withAlpha(0xFFFFFF, Math.round(10 * t)));
			}
			var pose = g.pose();
			pose.pushMatrix();
			pose.translate(x + 11, ry + (rowH - 2 - 16 * iconScale) / 2f);
			pose.scale(iconScale, iconScale);
			g.renderItem(new ItemStack(c.icon), 0, 0);
			pose.popMatrix();
			Type.LABEL.middle(g, Type.LABEL.ellipsize(c.title, w - 70), x + 32, ry, rowH - 2, sel ? Theme.TEXT : Colors.lerp(Theme.TEXT_2, Theme.TEXT, t));
			String n = String.valueOf(StyleManager.styles(c).size());
			int pw = Math.round(Type.MONO.width(n)) + 8;
			Draw.round(g, x + w - 12 - pw, ry + (rowH - 2 - 10) / 2, pw, 10, 5, sel ? 0x3339FF7A : 0x14FFFFFF);
			Type.MONO.draw(g, n, x + w - 12 - pw + 4, ry + (rowH - 2 - Type.MONO.cap()) / 2f, sel ? GREEN : Theme.TEXT_3);
			ry += rowH;
		}
	}

	private void packs(Ui ui, int x, int y, int w, int h) {
		GuiGraphics g = ui.g;
		boolean hov = ui.clickable("drop", x + 8, y, w - 16, 40, (b, mx, my) -> Util.getPlatform().openPath(StyleManager.folder()));
		float t = ui.anim.of("drop-h", hov, 18f);
		Draw.round(g, x + 8, y, w - 16, 40, Theme.R_LG, Colors.lerp(0x0C39FF7A, 0x1839FF7A, t));
		Draw.border(g, x + 8, y, w - 16, 40, Theme.R_LG, Colors.lerp(EDGE, EDGE_STRONG, t));
		Icon.PLUS.draw(g, x + 16, y + 9, 10, GREEN);
		Type.LABEL.draw(g, "Upload .zip", x + 30, y + 10, Theme.TEXT);
		Type.CAPTION.draw(g, Type.CAPTION.ellipsize("Drop packs or click", w - 46), x + 30, y + 23, Theme.TEXT_3);
		int ry = y + 48;
		if (StyleManager.packs().isEmpty()) {
			Type.BODY.centered(g, "No packs yet", x + w / 2f, ry + 8, Theme.TEXT_3);
			return;
		}
		for (StyleManager.StylePack p : StyleManager.packs()) {
			if (ry + 28 > y + h) break;
			Draw.card(g, x + 8, ry, w - 16, 28, Theme.R_MD, Theme.glass(CARD), EDGE);
			Type.LABEL.draw(g, Type.LABEL.ellipsize(p.name(), w - 50), x + 15, ry + 6, Theme.TEXT);
			int used = (int) p.counts().values().stream().filter(c -> c > 0).count();
			Type.CAPTION.draw(g, used + (used == 1 ? " item" : " items"), x + 15, ry + 17, used == 0 ? Theme.WARNING : Theme.TEXT_3);
			Widgets.button(ui, new Key("del", p.fileName()), x + w - 30, ry + 5, 18, 18, Icon.X, "", Widgets.Variant.DANGER, () -> {
				StyleManager.delete(p);
				StylePreviews.clear();
				Toasts.show(Icon.X, p.name() + " removed");
			});
			ry += 32;
		}
	}

	// ------------------------------------------------------------------ middle: gallery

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

	private void gallery(Ui ui, int x, int y, int w, int h) {
		GuiGraphics g = ui.g;
		int p = 12;
		g.renderItem(new ItemStack(category.icon), x + p, y + 11);
		Type.HEADING.draw(g, category.title, x + p + 22, y + 11, Theme.TEXT);
		int count = StyleManager.styles(category).size();
		String sub = count + (count == 1 ? " style" : " styles") + "  ·  " + StyleManager.displayName(StyleManager.selected(category));
		Type.CAPTION.draw(g, Type.CAPTION.ellipsize(sub, w - p * 2 - 22), x + p + 22, y + 24, Theme.TEXT_3);
		String favLabel = "Favorites " + StyleManager.favoriteCount(category);
		int segW = Math.round(Type.LABEL.width("All") + Type.LABEL.width(favLabel)) + 40;
		boolean stacked = w - p * 2 - 22 - segW < Type.HEADING.width(category.title) + 24;
		int headerH = 38;
		if (stacked) {
			Widgets.segmented(ui, "filter", x + p, y + 36, w - p * 2, 18, List.of("All", favLabel), favoritesOnly ? favLabel : "All",
				v -> { favoritesOnly = !v.equals("All"); scrollTarget = 0; });
			headerH = 60;
		} else {
			Widgets.segmented(ui, "filter", x + w - p - segW, y + 10, segW, 20, List.of("All", favLabel), favoritesOnly ? favLabel : "All",
				v -> { favoritesOnly = !v.equals("All"); scrollTarget = 0; });
		}
		Draw.hline(g, x + 1, y + headerH, w - 2, EDGE);

		int top = y + headerH + 8, bottom = y + h - 6;
		int cw = w - p * 2;
		int gap = 8;
		int cols = Math.max(2, Math.min(4, (cw + gap) / 84));
		int cardW = (cw - gap * (cols - 1)) / cols;
		int cardH = cardW + 22;
		List<String> list = visibleStyles();
		int rows = (list.size() + cols - 1) / cols;
		int content = rows * (cardH + gap);
		scrollTarget = Math.max(0, Math.min(Math.max(0, content - (bottom - top)), scrollTarget));
		scroll = ui.anim.to("gallery-scroll", scrollTarget, 18f);
		ui.scrollable("gallery", x, top, w, bottom - top, a -> scrollTarget -= (float) a * 32);
		ui.pushClip(x + 1, top - 2, w - 2, bottom - top + 2);
		String applied = StyleManager.selected(category);
		for (int i = 0; i < list.size(); i++) {
			String style = list.get(i);
			int cx = x + p + (i % cols) * (cardW + gap);
			int cy = top + (i / cols) * (cardH + gap) - Math.round(scroll);
			if (cy + cardH < top || cy > bottom) continue;
			card(ui, style, cx, cy, cardW, cardH, style.equals(applied));
		}
		if (list.isEmpty()) {
			Type.LABEL.centered(g, favoritesOnly ? "No favorites yet" : "No styles found", x + w / 2f, top + 24, Theme.TEXT_2);
			Type.CAPTION.centered(g, favoritesOnly ? "Star a style to pin it here" : "Upload a pack in the Packs tab", x + w / 2f, top + 38, Theme.TEXT_3);
		}
		ui.popClip();
		Widgets.scrollbar(ui, "gallery-bar", x + w - 5, top, bottom - top, scroll, content, ui.hover(x, top, w, bottom - top));
	}

	private void card(Ui ui, String style, int x, int y, int w, int h, boolean active) {
		GuiGraphics g = ui.g;
		boolean hov = ui.clickable(new Key("card", style), x, y, w, h, (b, mx, my) -> {
			if (b == 1) zoomed = style; else apply(style);
		});
		if (hov) hovered = style;
		float t = ui.anim.of(new Key("card-h", style), hov, 20f);
		float a = ui.anim.of(new Key("card-a", style), active, 14f);
		int lift = Math.round(t * 2);
		int cy = y - lift;
		if (t > 0.01f || a > 0.01f) Draw.shadow(g, x, cy, w, h, false, 0.5f * Math.max(t, a));
		Draw.round(g, x, cy, w, h, Theme.R_LG, Colors.lerp(Theme.glass(CARD), Theme.glass(CARD_HOVER), t));
		// preview stage with a green glow behind the active style
		int stage = w - 8;
		Draw.round(g, x + 4, cy + 4, stage, stage, Theme.R_MD, 0xFF070A08);
		if (a > 0.01f) Draw.glow(g, x + w / 2, cy + 4 + stage / 2, stage / 2 + 6, Colors.fade(0x5539FF7A, a));
		int size = Math.round(stage * 0.72f);
		StylePreviews.draw(g, category, style, x + (w - size) / 2, cy + 4 + (stage - size) / 2, size);
		Draw.border(g, x, cy, w, h, Theme.R_LG, Colors.lerp(Colors.lerp(EDGE, EDGE_STRONG, t), GREEN, a));

		// badges
		if (active) {
			int bw = Math.round(Type.CAPTION.width("ACTIVE")) + 10;
			Draw.round(g, x + 8, cy + 8, bw, 11, 5, GREEN);
			Type.CAPTION.middle(g, "ACTIVE", x + 13, cy + 8, 11, 0xFF04140A);
		} else if (!StyleManager.DEFAULT.equals(style) && StyleManager.pack(style).map(StyleManager.StylePack::isNew).orElse(false)) {
			int bw = Math.round(Type.CAPTION.width("NEW")) + 10;
			Draw.round(g, x + 8, cy + 8, bw, 11, 5, 0xCC0A0E0C);
			Draw.border(g, x + 8, cy + 8, bw, 11, 5, EDGE_STRONG);
			Type.CAPTION.middle(g, "NEW", x + 13, cy + 8, 11, GREEN);
		}
		boolean fav = StyleManager.isFavorite(category, style);
		if (fav || t > 0.01f) {
			boolean sh = ui.clickable(new Key("star", style), x + w - 20, cy + 6, 14, 14, (b, mx, my) -> StyleManager.toggleFavorite(category, style));
			Icon.STAR.draw(g, x + w - 19, cy + 7, 10, fav ? 0xFFF5D547 : Colors.fade(sh ? Theme.TEXT : Theme.TEXT_3, Math.max(t, fav ? 1 : 0)));
		}
		Type.LABEL.draw(g, Type.LABEL.ellipsize(StyleManager.displayName(style), w - 14), x + 7, cy + stage + 9, active ? GREEN : Theme.TEXT);
	}

	private void apply(String style) {
		StyleManager.select(category, style);
		StylesModule module = VisualPvP.get(StylesModule.class);
		if (!module.isEnabled()) module.restoreEnabled(true);
		int files = StyleManager.apply(true);
		Toasts.show(Icon.CHECK, category.title + " → " + StyleManager.displayName(style) + (files == 0 && !StyleManager.DEFAULT.equals(style) ? " (no files)" : ""));
	}

	// ------------------------------------------------------------------ right: inspector

	private void inspector(Ui ui, int x, int y, int w, int h) {
		GuiGraphics g = ui.g;
		int p = 10;
		String style = hovered != null ? hovered : StyleManager.selected(category);
		boolean active = style.equals(StyleManager.selected(category));
		Widgets.sectionLabel(g, x + p, y + 12, "Inspector");
		int box = w - p * 2;
		int boxH = Math.min(box, h - 118);
		int by = y + 26;
		Draw.round(g, x + p, by, box, boxH, Theme.R_LG, 0xFF070A08);
		Draw.glow(g, x + w / 2, by + boxH / 2, box / 2 + 10, active ? 0x4439FF7A : 0x1A39FF7A);
		Draw.border(g, x + p, by, box, boxH, Theme.R_LG, active ? EDGE_STRONG : EDGE);
		int size = Math.min(boxH, box) - 20;
		StylePreviews.draw(g, category, style, x + p + (box - size) / 2, by + (boxH - size) / 2, size);

		int iy = by + boxH + 10;
		Type.HEADING.draw(g, Type.HEADING.ellipsize(StyleManager.displayName(style), box), x + p, iy, Theme.TEXT);
		iy += 16;
		int bw = Widgets.badge(g, x + p, iy, active ? "Active" : "Not applied", active ? GREEN : Theme.TEXT_3);
		String desc = StyleManager.DEFAULT.equals(style) ? "Default look" : StyleManager.pack(style)
			.map(pk -> pk.counts().getOrDefault(category, 0) + " files").orElse("");
		Type.CAPTION.draw(g, Type.CAPTION.ellipsize(desc, box - bw - 6), x + p + bw + 6, iy + 3, Theme.TEXT_3);

		int ay = y + h - 54;
		String target = style;
		if (active) {
			Widgets.button(ui, "applied", x + p, ay, box, 22, Icon.CHECK, "Applied", Widgets.Variant.SECONDARY, () -> {});
		} else {
			Widgets.button(ui, "apply", x + p, ay, box, 22, Icon.ZAP, "Apply", Widgets.Variant.PRIMARY, () -> apply(target));
		}
		int half = (box - 6) / 2;
		Widgets.button(ui, "zoom", x + p, ay + 26, half, 20, Icon.ZOOM_IN, "Zoom", Widgets.Variant.GHOST, () -> zoomed = target);
		boolean fav = StyleManager.isFavorite(category, target);
		Widgets.button(ui, "fav", x + p + half + 6, ay + 26, box - half - 6, 20, Icon.STAR, fav ? "Saved" : "Favorite", Widgets.Variant.GHOST,
			() -> StyleManager.toggleFavorite(category, target));
	}

	// ------------------------------------------------------------------ bottom bar

	private void bottomBar(Ui ui, int y0) {
		GuiGraphics g = ui.g;
		int y = y0 + 5, h = BOTTOM_H - 10;
		int x = M;
		Widgets.button(ui, "upload", x, y, 78, h, Icon.PLUS, "Upload", Widgets.Variant.PRIMARY, () -> Util.getPlatform().openPath(StyleManager.folder()));
		Widgets.tooltip(ui, "upload-tip", ui.hover(x, y, 78, h), "Opens the styles folder · or drop .zip files on this window");
		x += 82;
		int presetsX = x;
		Widgets.button(ui, "presets", x, y, 80, h, Icon.LAYERS, "Presets", Widgets.Variant.SECONDARY, () -> presetsOpen = !presetsOpen);
		x += 84;
		Widgets.button(ui, "reset", x, y, 70, h, Icon.ROTATE_CCW, "Reset", Widgets.Variant.GHOST, () -> {
			StyleManager.resetAll();
			StyleManager.apply(VisualPvP.get(StylesModule.class).isEnabled());
			Toasts.show(Icon.ROTATE_CCW, "All styles reset to vanilla");
		});
		x += 74;

		float kx = width - M;
		String key = VisualPvP.menuKey.getTranslatedKeyMessage().getString();
		float kw = Widgets.kbd(g, 0, 0, key, true);
		kx -= kw;
		Widgets.kbd(g, kx, y + (h - 11) / 2f, key, false);
		Type.CAPTION.right(g, "Menu", kx - 5, y + (h - Type.CAPTION.cap()) / 2f, Theme.TEXT_3);

		String hint = "Click to apply  ·  Right-click to zoom";
		float hw = Type.CAPTION.width(hint);
		float hx = (x + kx - 40) / 2f - hw / 2f;
		if (hx > x + 6) Type.CAPTION.draw(g, hint, hx, y + (h - Type.CAPTION.cap()) / 2f, Theme.TEXT_4);

		if (presetsOpen) presetsPopover(ui, presetsX, y);
	}

	private void presetsPopover(Ui ui, int x, int anchorY) {
		List<String> names = new ArrayList<>(StyleManager.presets());
		int w = 150, rowH = 20, pad = 4;
		int h = (names.size() + 1) * rowH + pad * 2;
		int y = anchorY - h - 6;
		ui.overlay(new int[]{x, y, w, h}, () -> {
			GuiGraphics g = ui.g;
			Draw.shadow(g, x, y, w, h, true, 0.6f);
			Draw.card(g, x, y, w, h, Theme.R_LG, Theme.OVERLAY, EDGE_STRONG);
			int ry = y + pad;
			boolean hov = ui.clickable("preset-save", x + pad, ry, w - pad * 2, rowH, (b, mx, my) -> {
				String n = StyleManager.savePreset();
				Toasts.show(Icon.CHECK, n + " saved");
			});
			if (hov) Draw.round(g, x + pad, ry, w - pad * 2, rowH, Theme.R_SM, 0x1439FF7A);
			Icon.PLUS.draw(g, x + pad + 6, ry + 5, 10, GREEN);
			Type.LABEL.middle(g, "Save current loadout", x + pad + 22, ry, rowH, GREEN);
			ry += rowH;
			for (String n : names) {
				boolean rh = ui.clickable(new Key("preset", n), x + pad, ry, w - pad * 2 - 20, rowH, (b, mx, my) -> {
					StyleManager.loadPreset(n);
					StyleManager.apply(VisualPvP.get(StylesModule.class).isEnabled());
					presetsOpen = false;
					Toasts.show(Icon.CHECK, n + " loaded");
				});
				if (rh) Draw.round(g, x + pad, ry, w - pad * 2, rowH, Theme.R_SM, 0x10FFFFFF);
				Icon.LAYERS.draw(g, x + pad + 6, ry + 5, 10, Theme.TEXT_3);
				Type.BODY.middle(g, n, x + pad + 22, ry, rowH, Theme.TEXT);
				Widgets.button(ui, new Key("preset-del", n), x + w - pad - 18, ry + 2, 16, 16, Icon.X, "", Widgets.Variant.DANGER,
					() -> StyleManager.deletePreset(n));
				ry += rowH;
			}
		}, () -> presetsOpen = false);
	}

	// ------------------------------------------------------------------ zoom

	private void zoom(Ui ui) {
		String style = zoomed;
		int size = Math.min(width, height) - 100;
		int bw = size + 40, bh = size + 60;
		int x = (width - bw) / 2, y = (height - bh) / 2;
		ui.overlay(new int[]{0, 0, width, height}, () -> {
			GuiGraphics g = ui.g;
			g.fill(0, 0, width, height, 0xC0000000);
			Draw.shadow(g, x, y, bw, bh, true, 0.8f);
			Draw.round(g, x, y, bw, bh, Theme.R_XL, PANEL);
			Draw.glow(g, x + bw / 2, y + 20 + size / 2, size / 2 + 20, 0x3339FF7A);
			Draw.border(g, x, y, bw, bh, Theme.R_XL, EDGE_STRONG);
			StylePreviews.draw(g, category, style, x + 20, y + 16, size);
			Type.HEADING.centered(g, StyleManager.displayName(style), x + bw / 2f, y + bh - 34, Theme.TEXT);
			Type.CAPTION.centered(g, category.title + "  ·  click anywhere to close", x + bw / 2f, y + bh - 18, Theme.TEXT_3);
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
