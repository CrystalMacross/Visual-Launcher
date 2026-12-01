package net.visualpvp.modules.hud;

import net.minecraft.client.gui.GuiGraphics;
import net.visualpvp.hud.HudModule;
import net.visualpvp.module.Category;
import net.visualpvp.ui.Theme;
import net.visualpvp.ui.Type;

/** Draws the slot numbers 1-9 right above the vanilla hotbar. */
public class HotbarNumbersModule extends HudModule {
	public HotbarNumbersModule() { super("Hotbar Numbers", "Slot numbers above the hotbar", Category.HUD, true, 0.5, 0.9); }

	@Override
	public int[] anchoredPosition(int sw, int sh) {
		return new int[]{sw / 2 - 91, sh - 22};
	}

	@Override
	public void render(GuiGraphics g, boolean editor) {
		width = 182;
		height = 22;
		// top-left corner of each slot, clear of the item count in the bottom-right
		for (int i = 0; i < 9; i++) {
			Type.CAPTION.draw(g, String.valueOf(i + 1), i * 20 + 4, 4, 0xC0FFFFFF, true);
		}
	}
}
