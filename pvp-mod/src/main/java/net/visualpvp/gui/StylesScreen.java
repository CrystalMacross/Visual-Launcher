package net.visualpvp.gui;

import net.minecraft.util.Util;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.visual.StylesModule;
import net.visualpvp.styles.StyleCategory;
import net.visualpvp.styles.StyleManager;
import net.visualpvp.ui.*;
import org.jspecify.annotations.Nullable;
import org.lwjgl.glfw.GLFW;

import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Styles editor: uploaded packs on the left, one style choice per item category on the right. */
public class StylesScreen extends UiScreen {
	private record Key(Object a, Object b) {}

	private final @Nullable Screen parent;
	private @Nullable StyleCategory openSelect;
	private float packScroll, packScrollTarget;
	private boolean dirty;

	public StylesScreen(@Nullable Screen parent) {
		super(Component.literal("Styles"));
		this.parent = parent;
		StyleManager.refresh();
	}

	@Override
	public void onClose() {
		minecraft.setScreen(parent);
	}

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float delta) {
		if (VisualPvP.theme().blur.on()) super.renderBackground(g, mouseX, mouseY, delta);
		Draw.gradientV(g, 0, 0, width, height, Theme.glass(0x99050608), Theme.glass(0xCC050608));
	}

	@Override
	public void onFilesDrop(List<Path> files) {
		int n = StyleManager.importFiles(files);
		Toasts.show(n > 0 ? Icon.CHECK : Icon.INFO, n > 0 ? n + (n == 1 ? " pack added" : " packs added") : "Only .zip files can be added");
	}

	@Override
	protected void build(Ui ui) {
		GuiGraphics g = ui.g;
		int ww = Math.max(320, Math.min(620, width - 24)), wh = Math.max(220, Math.min(380, height - 16));
		int wx = (width - ww) / 2, wy = (height - wh) / 2;
		int leftW = Math.max(140, Math.min(210, ww * 2 / 5));
		Draw.shadow(g, wx, wy, ww, wh, true, 0.9f * VisualPvP.theme().opacity.f() / 100f);
		Draw.round(g, wx, wy, ww, wh, Theme.R_XL, Theme.glass(Theme.SIDEBAR));
		Draw.round(g, wx + leftW, wy, ww - leftW, wh, Theme.R_XL, Theme.glass(Theme.WINDOW));
		Draw.rect(g, wx + leftW, wy, Theme.R_XL, wh, Theme.glass(Theme.WINDOW));
		Draw.vline(g, wx + leftW, wy, wh, Theme.DIVIDER);
		Draw.border(g, wx, wy, ww, wh, Theme.R_XL, Theme.BORDER_STRONG);

		packs(ui, wx, wy, leftW, wh);
		categories(ui, wx + leftW, wy, ww - leftW, wh);
	}

	// ------------------------------------------------------------------ left: uploaded packs

	private void packs(Ui ui, int x, int y, int w, int h) {
		GuiGraphics g = ui.g;
		int p = 12;
		Widgets.button(ui, "back", x + p, y + 12, 22, 22, Icon.CHEVRON_LEFT, "", Widgets.Variant.SECONDARY, this::onClose);
		Type.HEADING.draw(g, "Styles", x + p + 30, y + 14, Theme.TEXT);
		int count = StyleManager.packs().size();
		Type.CAPTION.draw(g, count + (count == 1 ? " pack" : " packs"), x + p + 30, y + 28, Theme.TEXT_3);

		// drop zone / add button
		int dz = y + 46, dzH = 46;
		boolean hov = ui.clickable("open-folder", x + p, dz, w - p * 2, dzH, (b, mx, my) -> Util.getPlatform().openPath(StyleManager.folder()));
		float t = ui.anim.of("dz", hov, 18f);
		Draw.round(g, x + p, dz, w - p * 2, dzH, Theme.R_LG, Colors.lerp(Theme.glass(Theme.FIELD), Theme.glass(Theme.SURFACE_HOVER), t));
		Draw.border(g, x + p, dz, w - p * 2, dzH, Theme.R_LG, Colors.lerp(Theme.BORDER_STRONG, Theme.accent(0x90), t));
		Icon.PLUS.draw(g, x + p + 10, dz + 10, 12, Theme.accent());
		Type.LABEL.draw(g, "Add .zip", x + p + 28, dz + 12, Theme.TEXT);
		Type.CAPTION.draw(g, Type.CAPTION.ellipsize("Drop files here or click", w - p * 2 - 36), x + p + 28, dz + 26, Theme.TEXT_3);

		// list
		int top = dz + dzH + 10, bottom = y + h - 10, rowH = 34;
		List<StyleManager.StylePack> list = StyleManager.packs();
		int content = list.size() * (rowH + 4);
		packScrollTarget = Math.max(0, Math.min(Math.max(0, content - (bottom - top)), packScrollTarget));
		packScroll = ui.anim.to("pack-scroll", packScrollTarget, 18f);
		ui.scrollable("packs", x, top, w, bottom - top, a -> packScrollTarget -= (float) a * 30);
		ui.pushClip(x + 1, top, w - 2, bottom - top);
		if (list.isEmpty()) {
			Type.BODY.centered(g, "No packs yet", x + w / 2f, top + 14, Theme.TEXT_3);
			Type.CAPTION.centered(g, "Resource pack .zips", x + w / 2f, top + 28, Theme.TEXT_4);
		}
		int ry = top - Math.round(packScroll);
		for (StyleManager.StylePack pack : list) {
			Draw.card(g, x + p, ry, w - p * 2, rowH, Theme.R_MD, Theme.glass(Theme.SURFACE), Theme.BORDER);
			Type.LABEL.draw(g, Type.LABEL.ellipsize(pack.name(), w - p * 2 - 40), x + p + 10, ry + 8, Theme.TEXT);
			int used = (int) pack.counts().values().stream().filter(c -> c > 0).count();
			Type.CAPTION.draw(g, used == 0 ? "No matching items" : used + (used == 1 ? " category" : " categories"), x + p + 10, ry + 21,
				used == 0 ? Theme.WARNING : Theme.TEXT_3);
			int bx = x + w - p - 24;
			Widgets.button(ui, new Key("del", pack.fileName()), bx, ry + 7, 20, 20, Icon.X, "", Widgets.Variant.DANGER, () -> {
				StyleManager.delete(pack);
				dirty = true;
				Toasts.show(Icon.X, pack.name() + " removed");
			});
			ry += rowH + 4;
		}
		ui.popClip();
	}

	// ------------------------------------------------------------------ right: categories in order

	private void categories(Ui ui, int x, int y, int w, int h) {
		GuiGraphics g = ui.g;
		int p = 16;
		Type.HEADING.draw(g, "Items", x + p, y + 14, Theme.TEXT);
		Type.CAPTION.draw(g, "Pick a pack per item, then apply", x + p, y + 28, Theme.TEXT_3);
		boolean enabled = VisualPvP.get(StylesModule.class).isEnabled();
		int applyW = 84;
		Widgets.button(ui, "apply", x + w - p - applyW, y + 12, applyW, 24, Icon.CHECK, "Apply", dirty ? Widgets.Variant.PRIMARY : Widgets.Variant.SECONDARY, () -> {
			int files = StyleManager.apply(enabled);
			dirty = false;
			Toasts.show(Icon.CHECK, !enabled ? "Styles module is off" : files > 0 ? "Styles applied (" + files + " files)" : "Using default textures");
		});
		Draw.hline(g, x + 1, y + 46, w - 1, Theme.DIVIDER);

		int top = y + 54, bottom = y + h - 10;
		int n = StyleCategory.values().length;
		int rowH = Math.max(18, Math.min(28, (bottom - top) / n));
		for (int i = 0; i < n; i++) {
			StyleCategory c = StyleCategory.values()[i];
			int ry = top + i * rowH;
			if (i > 0) Draw.hline(g, x + p, ry, w - p * 2, Theme.DIVIDER);
			int iconY = ry + (rowH - 16) / 2;
			g.renderItem(new ItemStack(c.icon), x + p, iconY);
			Type.LABEL.middle(g, c.title, x + p + 24, ry, rowH, Theme.TEXT);

			List<String> options = new ArrayList<>();
			options.add(StyleManager.DEFAULT);
			for (StyleManager.StylePack pack : StyleManager.packs()) if (pack.has(c)) options.add(pack.name());
			String current = StyleManager.selected(c);
			String label = StyleManager.DEFAULT.equals(current) ? StyleManager.DEFAULT : current.replaceFirst("(?i)\\.zip$", "");
			int sw = Math.min(170, w / 2), sh = Math.min(20, rowH - 4);
			int sx = x + w - p - sw, sy = ry + (rowH - sh) / 2;
			boolean open = openSelect == c;
			Widgets.select(ui, new Key("sel", c), sx, sy, sw, sh, options.size() == 1 ? "Default (no pack has it)" : label, open,
				() -> openSelect = open ? null : c);
			if (open) {
				Widgets.popover(ui, new Key("pop", c), sx, sy + sh + 4, sw, options, label, choice -> {
					StyleManager.select(c, StyleManager.DEFAULT.equals(choice) ? null : choice + ".zip");
					dirty = true;
				}, () -> openSelect = null);
			}
		}
	}

	@Override
	public boolean keyPressed(KeyEvent e) {
		if (e.key() == GLFW.GLFW_KEY_ESCAPE && !ui.hasOverlay()) {
			onClose();
			return true;
		}
		return super.keyPressed(e);
	}
}
