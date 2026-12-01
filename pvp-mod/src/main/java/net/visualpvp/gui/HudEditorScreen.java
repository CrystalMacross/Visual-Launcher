package net.visualpvp.gui;

import com.mojang.blaze3d.platform.cursor.CursorTypes;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.network.chat.Component;
import net.visualpvp.VisualPvP;
import net.visualpvp.hud.HudLayout;
import net.visualpvp.hud.HudModule;
import net.visualpvp.hud.HudRenderer;
import net.visualpvp.ui.*;
import org.jspecify.annotations.Nullable;
import org.lwjgl.glfw.GLFW;

import java.util.List;

/** Drag HUD elements around. Snaps to screen edges, centre lines and other elements. */
public class HudEditorScreen extends UiScreen {
	private static final int SNAP = 4;
	private record Key(Object a, Object b) {}

	private final @Nullable Screen parent;
	private @Nullable HudModule dragging;
	private @Nullable HudModule selected;
	private double grabX, grabY;
	private int guideX = -1, guideY = -1;
	private boolean shiftDown;
	private final long opened = System.currentTimeMillis();

	public HudEditorScreen(@Nullable Screen parent) {
		super(Component.literal("HUD Editor"));
		this.parent = parent;
	}

	/** HUD positions must match the game exactly, so no zoom entrance here. */
	@Override
	protected float entranceScale() { return 1f; }

	@Override
	public void onClose() {
		VisualPvP.config().save();
		minecraft.setScreen(parent);
	}

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float delta) {
		Draw.gradientV(g, 0, 0, width, height, 0x66050608, 0x99050608);
		Draw.dots(g, 0, 0, width, height, 0x14FFFFFF);
	}

	private List<HudModule> enabled() {
		return VisualPvP.modules().hud().stream().filter(HudModule::isEnabled).toList();
	}

	@Override
	protected void build(Ui ui) {
		GuiGraphics g = ui.g;
		HudLayout.apply(width, height, true);
		if (selected != null && !selected.isEnabled()) selected = null;

		// centre axes + snap guides
		Draw.vline(g, width / 2, 0, height, 0x10FFFFFF);
		Draw.hline(g, 0, height / 2, width, 0x10FFFFFF);
		if (guideX >= 0) Draw.vline(g, guideX, 0, height, Theme.accent(0xC0));
		if (guideY >= 0) Draw.hline(g, 0, guideY, width, Theme.accent(0xC0));

		for (HudModule h : enabled()) element(ui, h);
		if (selected != null && dragging == null) elementToolbar(ui, selected);
		topBar(ui);
		hints(ui);
	}

	private void element(Ui ui, HudModule h) {
		GuiGraphics g = ui.g;
		HudRenderer.draw(g, h, width, height, true);
		int x = h.screenX(width), y = h.screenY(height), w = h.scaledWidth(), hh = h.scaledHeight();
		boolean hov = ui.pressable(new Key("el", h), x, y, w, hh, CursorTypes.RESIZE_ALL, (button, px, py) -> {
			if (button == 1) {
				minecraft.setScreen(new ClickGuiScreen(this, h));
				return;
			}
			selected = h;
			dragging = h;
			grabX = px - x;
			grabY = py - y;
		}, (px, py) -> { if (dragging == h) move(h, px, py); });
		float t = ui.anim.of(new Key("el-h", h), hov || selected == h, 22f);
		if (dragging == h) Draw.round(g, x - 2, y - 2, w + 4, hh + 4, Theme.R_SM, Theme.accent(0x1A));
		if (selected == h) {
			Draw.stroke(g, x - 2, y - 2, w + 4, hh + 4, Theme.R_SM, Theme.accent());
		} else if (t > 0.01f) {
			Draw.border(g, x - 2, y - 2, w + 4, hh + 4, Theme.R_SM, Colors.withAlpha(0xFFFFFF, Math.round(0x70 * t)));
		} else {
			Draw.border(g, x - 2, y - 2, w + 4, hh + 4, Theme.R_SM, 0x1EFFFFFF);
		}
		if (hov && dragging == null && selected != h) {
			Widgets.tooltip(ui, new Key("tip", h), true, h.name);
		}
	}

	private void elementToolbar(Ui ui, HudModule h) {
		GuiGraphics g = ui.g;
		int x = h.screenX(width), y = h.screenY(height), hh = h.scaledHeight();
		String name = h.name;
		int nameW = Math.round(Type.LABEL.width(name));
		int bw = 20, tw = nameW + 16 + 1 + 8 + bw + 34 + bw + 8 + 1 + 4 + bw * 2 + 4;
		int th = 26;
		int tx = Math.max(4, Math.min(width - tw - 4, x));
		int ty = y - th - 8 >= 34 ? y - th - 8 : Math.min(height - th - 4, y + hh + 8);
		Draw.shadow(g, tx, ty, tw, th, true, 0.6f);
		Draw.card(g, tx, ty, tw, th, Theme.R_LG, Theme.OVERLAY, Theme.BORDER_STRONG);
		ui.pressable(new Key("toolbar", h), tx, ty, tw, th, com.mojang.blaze3d.platform.cursor.CursorType.DEFAULT, (b, px, py) -> {}, (px, py) -> {});
		int cx = tx + 8;
		Type.LABEL.middle(g, name, cx, ty, th, Theme.TEXT);
		cx += nameW + 8;
		Draw.vline(g, cx, ty + 6, th - 12, Theme.BORDER_STRONG);
		cx += 8;
		Widgets.button(ui, "scale-down", cx, ty + 3, bw, bw, Icon.MINUS, "", Widgets.Variant.GHOST, () -> h.scale.set(h.scale.get() - 0.1));
		cx += bw;
		String pct = Math.round(h.scale.get() * 100) + "%";
		Type.MONO.centered(g, pct, cx + 17, ty + (th - Type.MONO.cap()) / 2f, Theme.TEXT_2);
		cx += 34;
		Widgets.button(ui, "scale-up", cx, ty + 3, bw, bw, Icon.PLUS, "", Widgets.Variant.GHOST, () -> h.scale.set(h.scale.get() + 0.1));
		cx += bw + 8;
		Draw.vline(g, cx, ty + 6, th - 12, Theme.BORDER_STRONG);
		cx += 4;
		Widgets.button(ui, "el-settings", cx, ty + 3, bw, bw, Icon.SLIDERS, "", Widgets.Variant.GHOST, () -> minecraft.setScreen(new ClickGuiScreen(this, h)));
		Widgets.tooltip(ui, "el-settings", ui.hover(cx, ty + 3, bw, bw), "Settings");
		cx += bw;
		int rx = cx;
		Widgets.button(ui, "el-reset", cx, ty + 3, bw, bw, Icon.ROTATE_CCW, "", Widgets.Variant.GHOST, () -> {
			h.resetPosition();
			Toasts.show(Icon.CHECK, h.name + " reset");
		});
		Widgets.tooltip(ui, "el-reset", ui.hover(rx, ty + 3, bw, bw), "Reset position & size");
	}

	private void topBar(Ui ui) {
		GuiGraphics g = ui.g;
		float hide = ui.anim.of("topbar-hidden", dragging != null, 14f);
		String title = "HUD Editor";
		int titleW = Math.round(Type.LABEL.width(title));
		int modsW = 70, resetW = 70, doneW = 62, h = 30;
		int w = 8 + 18 + 8 + titleW + 12 + 1 + 8 + modsW + 4 + resetW + 6 + doneW + 4;
		int x = (width - w) / 2, y = 10 - Math.round(hide * 46);
		Draw.shadow(g, x, y, w, h, true, 0.7f);
		Draw.card(g, x, y, w, h, Theme.R_LG + 2, Theme.OVERLAY, Theme.BORDER_STRONG);
		int cx = x + 8;
		Widgets.logo(g, cx, y + 6, 18);
		cx += 26;
		Type.LABEL.middle(g, title, cx, y, h, Theme.TEXT);
		cx += titleW + 12;
		Draw.vline(g, cx, y + 8, h - 16, Theme.BORDER_STRONG);
		cx += 8;
		Widgets.button(ui, "mods", cx, y + 4, modsW, 22, Icon.LAYOUT_GRID, "Mods", Widgets.Variant.GHOST, () -> minecraft.setScreen(new ClickGuiScreen(this)));
		cx += modsW + 4;
		Widgets.button(ui, "reset-all", cx, y + 4, resetW, 22, Icon.ROTATE_CCW, "Reset", Widgets.Variant.GHOST, () -> {
			for (HudModule m : VisualPvP.modules().hud()) m.resetPosition();
			Toasts.show(Icon.CHECK, "Layout reset");
		});
		Widgets.tooltip(ui, "reset-all", ui.hover(cx, y + 4, resetW, 22), "Reset every element to the auto layout");
		cx += resetW + 6;
		Widgets.button(ui, "done", cx, y + 4, doneW, 22, Icon.CHECK, "Done", Widgets.Variant.PRIMARY, this::onClose);
	}

	private void hints(Ui ui) {
		GuiGraphics g = ui.g;
		boolean show = dragging == null && System.currentTimeMillis() - opened < 8000;
		float a = ui.anim.of("hints", show, 6f);
		if (a < 0.01f) return;
		String[][] items = {{"Drag", "Move"}, {"Scroll", "Resize"}, {"Right-click", "Settings"}, {"Shift", "Free move"}};
		float w = 12;
		for (String[] it : items) w += Widgets.kbd(g, 0, 0, it[0], true) + 5 + Type.CAPTION.width(it[1]) + 14;
		int bw = Math.round(w), bh = 22;
		int x = (width - bw) / 2, y = height - bh - 12 + Math.round((1 - a) * 8);
		Draw.card(g, x, y, bw, bh, Theme.R_LG, Colors.fade(Theme.OVERLAY, a * 0.92f), Colors.fade(Theme.BORDER, a));
		if (a < 0.6f) return;
		float cx = x + 10;
		for (String[] it : items) {
			cx += Widgets.kbd(g, cx, y + 5.5f, it[0], false) + 5;
			Type.CAPTION.middle(g, it[1], cx, y, bh, Theme.TEXT_2);
			cx += Type.CAPTION.width(it[1]) + 14;
		}
	}

	// ------------------------------------------------------------------ dragging & snapping

	private void move(HudModule h, double px, double py) {
		int w = h.scaledWidth(), hh = h.scaledHeight();
		int x = (int) Math.round(px - grabX);
		int y = (int) Math.round(py - grabY);
		guideX = -1;
		guideY = -1;
		if (!shiftDown) {
			int[] xs = {0, width / 2 - w / 2, width - w};
			int[] ys = {0, height / 2 - hh / 2, height - hh};
			for (int i = 0; i < 3; i++) {
				if (Math.abs(x - xs[i]) <= SNAP) { x = xs[i]; if (i == 1) guideX = width / 2; }
				if (Math.abs(y - ys[i]) <= SNAP) { y = ys[i]; if (i == 1) guideY = height / 2; }
			}
			for (HudModule o : enabled()) {
				if (o == h) continue;
				int ox = o.screenX(width), oy = o.screenY(height), ow = o.scaledWidth(), oh = o.scaledHeight();
				int[][] xPairs = {{ox, ox}, {ox + ow, ox + ow}, {ox - w, ox}, {ox + ow + 2, ox + ow}, {ox + ow - w, ox + ow}};
				for (int[] p : xPairs) if (Math.abs(x - p[0]) <= SNAP) { x = p[0]; guideX = p[1]; }
				int[][] yPairs = {{oy, oy}, {oy + oh + 2, oy + oh}, {oy - hh - 2, oy}, {oy + oh - hh, oy + oh}};
				for (int[] p : yPairs) if (Math.abs(y - p[0]) <= SNAP) { y = p[0]; guideY = p[1]; }
			}
		}
		x = Math.max(0, Math.min(width - w, x));
		y = Math.max(0, Math.min(height - hh, y));
		h.setScreenPos(x, y, width, height);
	}

	@Override
	protected boolean onBackgroundClick(int button) {
		selected = null;
		return true;
	}

	@Override
	public boolean mouseDragged(MouseButtonEvent e, double dx, double dy) {
		shiftDown = e.hasShiftDown();
		return super.mouseDragged(e, dx, dy);
	}

	@Override
	public boolean mouseReleased(MouseButtonEvent e) {
		dragging = null;
		guideX = guideY = -1;
		return super.mouseReleased(e);
	}

	@Override
	public boolean mouseScrolled(double mx, double my, double h, double v) {
		for (int i = enabled().size() - 1; i >= 0; i--) {
			HudModule m = enabled().get(i);
			if (Draw.inside(mx, my, m.screenX(width), m.screenY(height), m.scaledWidth(), m.scaledHeight())) {
				m.scale.set(m.scale.get() + (v > 0 ? 0.05 : -0.05));
				selected = m;
				return true;
			}
		}
		return super.mouseScrolled(mx, my, h, v);
	}

	@Override
	public boolean keyPressed(KeyEvent e) {
		if (e.key() == GLFW.GLFW_KEY_ESCAPE) {
			if (selected != null) { selected = null; return true; }
			onClose();
			return true;
		}
		// arrow keys nudge the selected element by one pixel
		if (selected != null) {
			int dx = e.key() == GLFW.GLFW_KEY_LEFT ? -1 : e.key() == GLFW.GLFW_KEY_RIGHT ? 1 : 0;
			int dy = e.key() == GLFW.GLFW_KEY_UP ? -1 : e.key() == GLFW.GLFW_KEY_DOWN ? 1 : 0;
			if (dx != 0 || dy != 0) {
				int step = e.hasShiftDown() ? 10 : 1;
				int x = Math.max(0, Math.min(width - selected.scaledWidth(), selected.screenX(width) + dx * step));
				int y = Math.max(0, Math.min(height - selected.scaledHeight(), selected.screenY(height) + dy * step));
				selected.setScreenPos(x, y, width, height);
				return true;
			}
		}
		return super.keyPressed(e);
	}
}
