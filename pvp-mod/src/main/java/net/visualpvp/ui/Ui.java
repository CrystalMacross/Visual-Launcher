package net.visualpvp.ui;

import com.mojang.blaze3d.platform.cursor.CursorType;
import com.mojang.blaze3d.platform.cursor.CursorTypes;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.input.CharacterEvent;
import net.minecraft.client.input.KeyEvent;
import org.jspecify.annotations.Nullable;

import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.List;

/**
 * Immediate-mode interaction context. Widgets draw themselves and register their interactive
 * area in the same call, so layout lives in one place and render/click code can never drift apart.
 * Areas registered in the previous frame receive the input events.
 */
public final class Ui {
	@FunctionalInterface public interface Click { void click(int button, double x, double y); }
	@FunctionalInterface public interface Drag { void drag(double x, double y); }
	@FunctionalInterface public interface Scroll { void scroll(double amount); }

	private record Hit(int x, int y, int w, int h, int layer, Object id,
		@Nullable Click click, @Nullable Drag drag, @Nullable Scroll scroll, CursorType cursor) {}

	public GuiGraphics g;
	public double mx, my;
	public float dt;
	public final Anim anim = new Anim();

	private List<Hit> hits = new ArrayList<>();
	private List<Hit> building = new ArrayList<>();
	private final ArrayDeque<int[]> clips = new ArrayDeque<>();
	private final List<Runnable> overlays = new ArrayList<>();
	private int layer;
	/** Overlay area published by the previous frame (used for hover and input). */
	private int @Nullable [] blocker;
	private int @Nullable [] nextBlocker;
	private @Nullable Runnable nextOutside;
	private @Nullable Hit pressed;
	private @Nullable Object focus;
	private CursorType cursor = CursorType.DEFAULT;
	/** Called when a click lands on nothing in the overlay layer (closes popovers). */
	private @Nullable Runnable onOutsideOverlay;

	// ------------------------------------------------------------------ frame

	public void begin(GuiGraphics g, double mx, double my, float dt) {
		this.g = g;
		this.mx = mx;
		this.my = my;
		this.dt = dt;
		anim.frame(dt);
		building = new ArrayList<>();
		clips.clear();
		overlays.clear();
		nextBlocker = null;
		nextOutside = null;
		layer = 0;
		cursor = pressed != null && pressed.drag != null ? pressed.cursor : CursorType.DEFAULT;
	}

	/** Draw deferred overlays (popovers, tooltips) on top and publish this frame's hit areas. */
	public void end() {
		List<Runnable> list = new ArrayList<>(overlays);
		overlays.clear();
		layer = 1;
		for (Runnable r : list) r.run();
		layer = 0;
		hits = building;
		blocker = nextBlocker;
		onOutsideOverlay = nextOutside;
		g.requestCursor(cursor);
	}

	/** Defer drawing to the overlay layer; {@code block} is the area it covers (blocks hover below). */
	public void overlay(int[] block, Runnable draw, Runnable onOutside) {
		this.nextBlocker = block;
		this.nextOutside = onOutside;
		overlays.add(draw);
	}

	/** Draw on top without blocking input below (tooltips, toasts). */
	public void overlay(Runnable draw) { overlays.add(draw); }

	private void clearOverlay() {
		blocker = null;
		onOutsideOverlay = null;
	}

	/** True while a popover from the last frame is open. */
	public boolean hasOverlay() { return blocker != null; }

	/** Close any open popover (e.g. on Escape). */
	public void dismissOverlay() {
		Runnable r = onOutsideOverlay;
		clearOverlay();
		if (r != null) r.run();
	}

	// ------------------------------------------------------------------ clipping

	public void pushClip(int x, int y, int w, int h) {
		int[] c = {x, y, x + w, y + h};
		int[] top = clips.peek();
		if (top != null) {
			c[0] = Math.max(c[0], top[0]);
			c[1] = Math.max(c[1], top[1]);
			c[2] = Math.min(c[2], top[2]);
			c[3] = Math.min(c[3], top[3]);
		}
		clips.push(c);
		g.enableScissor(c[0], c[1], Math.max(c[0], c[2]), Math.max(c[1], c[3]));
	}

	public void popClip() {
		clips.pop();
		g.disableScissor();
	}

	// ------------------------------------------------------------------ hover & registration

	private boolean visible(double x, double y) {
		int[] c = clips.peek();
		return c == null || (x >= c[0] && x < c[2] && y >= c[1] && y < c[3]);
	}

	private boolean blocked(double x, double y) {
		return layer == 0 && blocker != null && Draw.inside(x, y, blocker[0], blocker[1], blocker[2], blocker[3]);
	}

	/** Is the mouse over this area (respecting clips and overlays)? */
	public boolean hover(int x, int y, int w, int h) {
		return Draw.inside(mx, my, x, y, w, h) && visible(mx, my) && !blocked(mx, my);
	}

	/** Is the area currently held down with the mouse? */
	public boolean active(Object id) { return pressed != null && pressed.id.equals(id); }

	private void register(int x, int y, int w, int h, Object id, @Nullable Click click, @Nullable Drag drag, @Nullable Scroll scroll, CursorType c) {
		int[] cl = clips.peek();
		int x0 = x, y0 = y, x1 = x + w, y1 = y + h;
		if (cl != null) {
			x0 = Math.max(x0, cl[0]); y0 = Math.max(y0, cl[1]);
			x1 = Math.min(x1, cl[2]); y1 = Math.min(y1, cl[3]);
		}
		if (x1 <= x0 || y1 <= y0) return;
		building.add(new Hit(x0, y0, x1 - x0, y1 - y0, layer, id, click, drag, scroll, c));
		if (c != CursorType.DEFAULT && scroll == null && hover(x, y, w, h)) cursor = c;
	}

	/** Clickable area. Returns hover state for convenience. */
	public boolean clickable(Object id, int x, int y, int w, int h, Click click) {
		register(x, y, w, h, id, click, null, null, CursorTypes.POINTING_HAND);
		return hover(x, y, w, h);
	}

	/** Area that starts a drag on press; {@code drag} also runs on the initial press. */
	public boolean draggable(Object id, int x, int y, int w, int h, CursorType c, Drag drag) {
		register(x, y, w, h, id, (b, px, py) -> drag.drag(px, py), drag, null, c);
		return hover(x, y, w, h) || active(id);
	}

	/** Area with separate press (any button) and drag handlers. */
	public boolean pressable(Object id, int x, int y, int w, int h, CursorType c, Click press, Drag drag) {
		register(x, y, w, h, id, press, drag, null, c);
		return hover(x, y, w, h) || active(id);
	}

	public void scrollable(Object id, int x, int y, int w, int h, Scroll scroll) {
		register(x, y, w, h, id, null, null, scroll, CursorType.DEFAULT);
	}

	/** Text input area: clicking focuses it. */
	public boolean input(TextField field, int x, int y, int w, int h) {
		register(x, y, w, h, field, (b, px, py) -> focus = field, null, null, CursorTypes.IBEAM);
		return hover(x, y, w, h);
	}

	public void setCursor(CursorType c) { cursor = c; }

	// ------------------------------------------------------------------ focus

	public boolean focused(Object id) { return focus != null && focus.equals(id); }
	public void focus(@Nullable Object id) { focus = id; }
	public @Nullable Object focus() { return focus; }

	// ------------------------------------------------------------------ input dispatch

	private @Nullable Hit top(double x, double y, boolean scroll) {
		for (int i = hits.size() - 1; i >= 0; i--) {
			Hit h = hits.get(i);
			if ((scroll ? h.scroll != null : h.scroll == null) && Draw.inside(x, y, h.x, h.y, h.w, h.h)) {
				if (h.layer == 0 && blocker != null && Draw.inside(x, y, blocker[0], blocker[1], blocker[2], blocker[3])) continue;
				return h;
			}
		}
		return null;
	}

	public boolean mouseClicked(double x, double y, int button) {
		Hit h = top(x, y, false);
		if (blocker != null && (h == null || h.layer == 0)) {
			Runnable outside = onOutsideOverlay;
			clearOverlay();
			if (outside != null) outside.run();
			return true;
		}
		if (focus instanceof TextField && (h == null || !h.id.equals(focus))) focus = null;
		if (h == null || h.click == null) return false;
		pressed = h;
		h.click.click(button, x, y);
		return true;
	}

	public boolean mouseDragged(double x, double y) {
		if (pressed != null && pressed.drag != null) {
			pressed.drag.drag(x, y);
			return true;
		}
		return false;
	}

	public void mouseReleased() { pressed = null; }

	public boolean mouseScrolled(double x, double y, double amount) {
		Hit h = top(x, y, true);
		if (h == null) return false;
		h.scroll.scroll(amount);
		return true;
	}

	/** @return true when a focused text field consumed the key. */
	public boolean keyPressed(KeyEvent e) {
		if (focus instanceof TextField tf) {
			if (e.key() == org.lwjgl.glfw.GLFW.GLFW_KEY_ESCAPE || e.key() == org.lwjgl.glfw.GLFW.GLFW_KEY_ENTER) {
				tf.key(e);
				focus = null;
				return true;
			}
			return tf.key(e);
		}
		return false;
	}

	public boolean charTyped(CharacterEvent e) {
		return focus instanceof TextField tf && tf.typed(e);
	}
}
