package net.visualpvp.gui;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.network.chat.Component;
import net.visualpvp.VisualPvP;
import net.visualpvp.hud.HudModule;
import net.visualpvp.hud.HudRenderer;
import net.visualpvp.util.Render2D;
import org.jspecify.annotations.Nullable;
import org.lwjgl.glfw.GLFW;

import java.util.List;

/** Drag HUD elements around. Snaps to screen edges, centre lines and other elements. */
public class HudEditorScreen extends Screen {
	private static final int SNAP = 4;
	private final @Nullable Screen parent;
	private @Nullable HudModule dragging;
	private double grabX, grabY;
	private int guideX = -1, guideY = -1;

	public HudEditorScreen(@Nullable Screen parent) {
		super(Component.literal("HUD Editor"));
		this.parent = parent;
	}

	@Override
	public boolean isPauseScreen() { return false; }

	@Override
	public void onClose() {
		VisualPvP.config().save();
		minecraft.setScreen(parent);
	}

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float delta) {
		g.fillGradient(0, 0, width, height, 0x50000000, 0x70000000);
		// grid
		for (int x = 0; x < width; x += 20) Render2D.rect(g, x, 0, 1, height, 0x0CFFFFFF);
		for (int y = 0; y < height; y += 20) Render2D.rect(g, 0, y, width, 1, 0x0CFFFFFF);
	}

	private List<HudModule> enabled() {
		return VisualPvP.modules().hud().stream().filter(HudModule::isEnabled).toList();
	}

	@Override
	public void render(GuiGraphics g, int mouseX, int mouseY, float delta) {
		Render2D.rect(g, width / 2, 0, 1, height, 0x18FFFFFF);
		Render2D.rect(g, 0, height / 2, width, 1, 0x18FFFFFF);
		if (guideX >= 0) Render2D.rect(g, guideX, 0, 1, height, VisualPvP.accent());
		if (guideY >= 0) Render2D.rect(g, 0, guideY, width, 1, VisualPvP.accent());

		net.visualpvp.hud.HudLayout.apply(width, height, true);
		HudModule hovered = hovered(mouseX, mouseY);
		for (HudModule h : enabled()) {
			HudRenderer.draw(g, h, width, height, true);
			int x = h.screenX(width), y = h.screenY(height), w = h.scaledWidth(), hh = h.scaledHeight();
			boolean active = h == dragging || h == hovered;
			int col = active ? VisualPvP.accent() : 0x60FFFFFF;
			Render2D.rect(g, x - 1, y - 1, w + 2, 1, col);
			Render2D.rect(g, x - 1, y + hh, w + 2, 1, col);
			Render2D.rect(g, x - 1, y, 1, hh, col);
			Render2D.rect(g, x + w, y, 1, hh, col);
			if (active) {
				String label = h.name + "  " + Math.round(h.scale.get() * 100) + "%";
				int ly = y > 12 ? y - 11 : y + hh + 3;
				int lw = Render2D.width(label) + 6;
				Render2D.rounded(g, x - 1, ly - 1, lw, 11, 3, VisualPvP.accent());
				Render2D.text(g, label, x + 2, ly + 1, 0xFFFFFFFF, false);
			}
		}

		// toolbar
		int bw = 90, bh = 18, gap = 6;
		int total = bw * 3 + gap * 2;
		int bx = (width - total) / 2, by = height / 2 - 30;
		if (dragging == null) {
			button(g, mouseX, mouseY, bx, by, bw, bh, "Open Mods", true);
			button(g, mouseX, mouseY, bx + bw + gap, by, bw, bh, "Reset Layout", false);
			button(g, mouseX, mouseY, bx + (bw + gap) * 2, by, bw, bh, "Done", false);
			Render2D.centered(g, "Drag to move · Scroll to resize · Right-click for settings", width / 2, by + bh + 8, 0xFFB0B0C0, true);
		}
	}

	private void button(GuiGraphics g, int mx, int my, int x, int y, int w, int h, String text, boolean primary) {
		boolean hov = Render2D.hover(mx, my, x, y, w, h);
		int bg = primary ? VisualPvP.accent() : 0xE0181822;
		if (hov) bg = Render2D.lerpColor(bg, 0xFFFFFFFF, 0.12f);
		Render2D.rounded(g, x, y, w, h, 5, bg);
		Render2D.centered(g, text, x + w / 2, y + 5, 0xFFFFFFFF, false);
	}

	private @Nullable HudModule hovered(double mx, double my) {
		List<HudModule> list = enabled();
		for (int i = list.size() - 1; i >= 0; i--) {
			HudModule h = list.get(i);
			if (Render2D.hover(mx, my, h.screenX(width), h.screenY(height), h.scaledWidth(), h.scaledHeight())) return h;
		}
		return null;
	}

	@Override
	public boolean mouseClicked(MouseButtonEvent event, boolean doubleClick) {
		double mx = event.x(), my = event.y();
		int bw = 90, bh = 18, gap = 6;
		int total = bw * 3 + gap * 2;
		int bx = (width - total) / 2, by = height / 2 - 30;
		HudModule h = hovered(mx, my);
		if (h == null) {
			if (Render2D.hover(mx, my, bx, by, bw, bh)) { minecraft.setScreen(new ClickGuiScreen(this)); return true; }
			if (Render2D.hover(mx, my, bx + bw + gap, by, bw, bh)) {
				for (HudModule m : VisualPvP.modules().hud()) m.resetPosition();
				return true;
			}
			if (Render2D.hover(mx, my, bx + (bw + gap) * 2, by, bw, bh)) { onClose(); return true; }
			return false;
		}
		if (event.button() == 1) {
			minecraft.setScreen(new ClickGuiScreen(this, h));
			return true;
		}
		dragging = h;
		grabX = mx - h.screenX(width);
		grabY = my - h.screenY(height);
		return true;
	}

	@Override
	public boolean mouseDragged(MouseButtonEvent event, double dx, double dy) {
		if (dragging == null) return false;
		int w = dragging.scaledWidth(), h = dragging.scaledHeight();
		int x = (int) Math.round(event.x() - grabX);
		int y = (int) Math.round(event.y() - grabY);
		guideX = -1;
		guideY = -1;
		boolean free = event.hasShiftDown();
		if (!free) {
			// screen edges and centre
			int[] xs = {0, width / 2 - w / 2, width - w};
			int[] ys = {0, height / 2 - h / 2, height - h};
			for (int i = 0; i < 3; i++) {
				if (Math.abs(x - xs[i]) <= SNAP) { x = xs[i]; if (i == 1) guideX = width / 2; }
				if (Math.abs(y - ys[i]) <= SNAP) { y = ys[i]; if (i == 1) guideY = height / 2; }
			}
			// other elements
			for (HudModule o : enabled()) {
				if (o == dragging) continue;
				int ox = o.screenX(width), oy = o.screenY(height), ow = o.scaledWidth(), oh = o.scaledHeight();
				int[][] xPairs = {{ox, ox}, {ox + ow, ox + ow}, {ox - w, ox}, {ox + ow + 2, ox + ow}, {ox + ow - w, ox + ow}};
				for (int[] p : xPairs) if (Math.abs(x - p[0]) <= SNAP) { x = p[0]; guideX = p[1]; }
				int[][] yPairs = {{oy, oy}, {oy + oh + 2, oy + oh}, {oy - h - 2, oy}, {oy + oh - h, oy + oh}};
				for (int[] p : yPairs) if (Math.abs(y - p[0]) <= SNAP) { y = p[0]; guideY = p[1]; }
			}
		}
		x = Math.max(0, Math.min(width - w, x));
		y = Math.max(0, Math.min(height - h, y));
		dragging.setScreenPos(x, y, width, height);
		return true;
	}

	@Override
	public boolean mouseReleased(MouseButtonEvent event) {
		dragging = null;
		guideX = guideY = -1;
		return true;
	}

	@Override
	public boolean mouseScrolled(double mx, double my, double h, double v) {
		HudModule m = hovered(mx, my);
		if (m != null) {
			m.scale.set(m.scale.get() + (v > 0 ? 0.05 : -0.05));
			return true;
		}
		return false;
	}

	@Override
	public boolean keyPressed(KeyEvent event) {
		if (event.key() == GLFW.GLFW_KEY_ESCAPE) { onClose(); return true; }
		return super.keyPressed(event);
	}
}
