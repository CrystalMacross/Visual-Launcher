package net.visualpvp.module;

import net.minecraft.client.Minecraft;
import net.visualpvp.setting.*;

import java.util.ArrayList;
import java.util.List;

public abstract class Module {
	protected static final Minecraft mc = Minecraft.getInstance();

	public final String name;
	public final String description;
	public final Category category;
	private final List<Setting<?>> settings = new ArrayList<>();
	private boolean enabled;
	/** GLFW key that toggles this module, -1 = none. */
	public int keybind = -1;
	/** Edge detection for the keybind (handled in VisualPvP's tick). */
	public boolean keyWasDown;
	/** Smoothed 0..1 value used by the GUI toggle animation. */
	public float toggleAnim;

	protected Module(String name, String description, Category category, boolean enabledByDefault) {
		this.name = name;
		this.description = description;
		this.category = category;
		this.enabled = enabledByDefault;
		this.toggleAnim = enabledByDefault ? 1f : 0f;
	}

	public boolean isEnabled() { return enabled; }

	public void setEnabled(boolean on) {
		if (on == enabled) return;
		enabled = on;
		if (on) onEnable(); else onDisable();
	}

	public void toggle() { setEnabled(!enabled); }

	/** Restore the saved state without running onEnable/onDisable (used while loading the config at startup). */
	public void restoreEnabled(boolean on) {
		enabled = on;
		toggleAnim = on ? 1f : 0f;
	}

	/** A module with its own editor screen returns it here (shown as a button in its settings). */
	public net.minecraft.client.gui.screens.Screen editor(net.minecraft.client.gui.screens.Screen parent) { return null; }

	public boolean hasEditor() { return false; }

	protected void onEnable() {}
	protected void onDisable() {}
	public void onTick() {}

	public List<Setting<?>> getSettings() { return settings; }

	protected <S extends Setting<?>> S add(S setting) {
		settings.add(setting);
		return setting;
	}

	protected BoolSetting bool(String name, boolean def) { return add(new BoolSetting(name, def)); }
	protected SliderSetting slider(String name, double def, double min, double max, double step) { return add(new SliderSetting(name, def, min, max, step)); }
	protected SliderSetting slider(String name, double def, double min, double max, double step, String suffix) { return add(new SliderSetting(name, def, min, max, step, suffix)); }
	protected ModeSetting mode(String name, String def, String... modes) { return add(new ModeSetting(name, def, modes)); }
	protected ColorSetting color(String name, int argb) { return add(new ColorSetting(name, argb)); }
}
