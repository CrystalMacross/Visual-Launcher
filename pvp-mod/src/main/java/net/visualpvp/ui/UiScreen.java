package net.visualpvp.ui;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.CharacterEvent;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.network.chat.Component;
import org.lwjgl.glfw.GLFW;

/**
 * Base for the client's screens: drives the {@link Ui} context, an optional zoom-in entrance
 * (with mouse coordinates mapped back through it) and input forwarding.
 */
public abstract class UiScreen extends Screen {
	protected final Ui ui = new Ui();
	private long lastFrame = System.nanoTime();
	/** Entrance progress 0..1. */
	protected float intro;
	private float scale = 1f;

	protected UiScreen(Component title) { super(title); }

	/** Build and draw the UI for this frame. */
	protected abstract void build(Ui ui);

	/** Scale (0..1 progress) applied around the screen centre during the entrance. */
	protected float entranceScale() { return 0.97f; }

	@Override
	public boolean isPauseScreen() { return false; }

	@Override
	public final void render(GuiGraphics g, int mouseX, int mouseY, float delta) {
		long now = System.nanoTime();
		float dt = Math.min(0.1f, (now - lastFrame) / 1e9f);
		lastFrame = now;
		intro = Theme.animations() ? Draw.approach(intro, 1f, 11f, dt) : 1f;
		scale = entranceScale() + (1f - entranceScale()) * intro;

		var pose = g.pose();
		pose.pushMatrix();
		pose.translate(width / 2f, height / 2f);
		pose.scale(scale, scale);
		pose.translate(-width / 2f, -height / 2f);
		ui.begin(g, mapX(mouseX), mapY(mouseY), dt);
		build(ui);
		ui.end();
		pose.popMatrix();
		Toasts.render(g, width, height);
	}

	private double mapX(double x) { return width / 2.0 + (x - width / 2.0) / scale; }
	private double mapY(double y) { return height / 2.0 + (y - height / 2.0) / scale; }

	@Override
	public boolean mouseClicked(MouseButtonEvent e, boolean doubleClick) {
		if (ui.mouseClicked(mapX(e.x()), mapY(e.y()), e.button())) return true;
		return onBackgroundClick(e.button());
	}

	/** Click that hit no widget. */
	protected boolean onBackgroundClick(int button) { return false; }

	@Override
	public boolean mouseDragged(MouseButtonEvent e, double dx, double dy) {
		return ui.mouseDragged(mapX(e.x()), mapY(e.y()));
	}

	@Override
	public boolean mouseReleased(MouseButtonEvent e) {
		ui.mouseReleased();
		return true;
	}

	@Override
	public boolean mouseScrolled(double x, double y, double h, double v) {
		return ui.mouseScrolled(mapX(x), mapY(y), v);
	}

	@Override
	public boolean keyPressed(KeyEvent e) {
		if (ui.keyPressed(e)) return true;
		if (e.key() == GLFW.GLFW_KEY_ESCAPE && ui.hasOverlay()) {
			ui.dismissOverlay();
			return true;
		}
		return super.keyPressed(e);
	}

	@Override
	public boolean charTyped(CharacterEvent e) {
		return ui.charTyped(e) || super.charTyped(e);
	}
}
