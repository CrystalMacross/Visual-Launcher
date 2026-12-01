package net.visualpvp.modules.visual;

import net.minecraft.client.gui.screens.Screen;
import net.visualpvp.gui.StylesScreen;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.styles.StyleManager;

/** Pick a texture style per item (sword, crystal, obsidian, ...) from uploaded resource pack zips. */
public class StylesModule extends Module {
	public StylesModule() { super("Styles", "Per-item texture styles from your own pack .zips", Category.VISUAL, true); }

	@Override
	public Screen editor(Screen parent) { return new StylesScreen(parent); }

	@Override
	public boolean hasEditor() { return true; }

	@Override
	protected void onEnable() { if (mcReady()) StyleManager.apply(true); }

	@Override
	protected void onDisable() { if (mcReady()) StyleManager.apply(false); }

	private static boolean mcReady() { return mc.options != null && mc.getResourcePackRepository() != null && mc.getOverlay() == null; }
}
