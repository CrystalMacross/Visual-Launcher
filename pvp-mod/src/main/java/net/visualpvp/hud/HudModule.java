package net.visualpvp.hud;

import net.minecraft.client.gui.GuiGraphics;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.SliderSetting;

/**
 * A draggable HUD element. Position is stored as fraction of the screen so it survives
 * window and GUI scale changes.
 */
public abstract class HudModule extends Module {
	public double relX, relY;
	public final double defX, defY;
	/** Auto layout slot until the user moves the element: 0 = left column, 1 = right column, 2 = top centre, -1 = fixed default. */
	public int autoColumn = -1;
	/** True once the user placed the element in the HUD editor. */
	public boolean custom;
	/** Position computed by {@link HudLayout} for auto-stacked elements. */
	public int autoX, autoY;
	public final SliderSetting scale;
	/** Size of the last rendered frame in unscaled GUI pixels. */
	public int width = 40, height = 12;

	protected HudModule(String name, String description, boolean enabled, double defX, double defY) {
		this(name, description, Category.HUD, enabled, defX, defY);
	}

	protected HudModule(String name, String description, Category category, boolean enabled, double defX, double defY) {
		super(name, description, category, enabled);
		this.relX = this.defX = defX;
		this.relY = this.defY = defY;
		this.scale = slider("Scale", 1.0, 0.5, 2.0, 0.05, "x");
	}

	/**
	 * Draw at local origin (0,0). Set {@link #width}/{@link #height}.
	 * @param editor true when drawn inside the HUD editor (show placeholder data).
	 */
	public abstract void render(GuiGraphics g, boolean editor);

	/** Whether the element has something to show right now (editor always shows it). */
	public boolean shouldRender() { return true; }

	public boolean isAuto() { return !custom && autoColumn >= 0; }

	/**
	 * Elements tied to a vanilla HUD part (e.g. next to the hotbar) return their own automatic
	 * position here instead of joining a column. {@code null} = use the column.
	 */
	public int[] anchoredPosition(int screenW, int screenH) { return null; }

	public HudModule column(int column) {
		this.autoColumn = column;
		return this;
	}

	public int screenX(int screenW) {
		if (isAuto()) return autoX;
		int w = scaledWidth();
		return (int) Math.round(Math.max(0, Math.min(screenW - w, relX * screenW)));
	}

	public int screenY(int screenH) {
		if (isAuto()) return autoY;
		int h = scaledHeight();
		return (int) Math.round(Math.max(0, Math.min(screenH - h, relY * screenH)));
	}

	public int scaledWidth() { return (int) Math.ceil(width * scale.get()); }
	public int scaledHeight() { return (int) Math.ceil(height * scale.get()); }

	public void setScreenPos(int x, int y, int screenW, int screenH) {
		custom = true;
		relX = screenW <= 0 ? 0 : x / (double) screenW;
		relY = screenH <= 0 ? 0 : y / (double) screenH;
	}

	public void resetPosition() {
		relX = defX;
		relY = defY;
		custom = false;
		scale.reset();
	}
}
