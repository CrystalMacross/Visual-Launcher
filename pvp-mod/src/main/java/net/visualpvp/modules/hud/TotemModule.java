package net.visualpvp.modules.hud;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.visualpvp.hud.HudModule;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.setting.ModeSetting;

/**
 * Totem icon with the count drawn over it in the vanilla font. By default it is locked between
 * the health and the food bar, right above the hotbar.
 */
public class TotemModule extends HudModule {
	private static final ItemStack ICON = new ItemStack(Items.TOTEM_OF_UNDYING);
	private final ModeSetting anchor = mode("Position", "Between Hearts & Food", "Between Hearts & Food", "Free");
	private final ColorSetting countColor = color("Count Color", 0xFF55FF55);
	private final BoolSetting hideWhenNone = bool("Hide When Zero", false);

	public TotemModule() { super("Totem Counter", "Totem count between hearts and food bar", true, 0.5, 0.85); }

	private boolean anchored() { return anchor.is("Between Hearts & Food"); }

	/** Locked in place while anchored, even after dragging in the editor. */
	@Override
	public boolean isAuto() { return anchored() || super.isAuto(); }

	@Override
	public int[] anchoredPosition(int sw, int sh) {
		if (!anchored()) return null;
		// hearts end at centre-11, food starts at centre+10, both rows start 39 px above the bottom
		// 10 px higher than the heart row so the count stays clear of the XP level number
		return new int[]{sw / 2 - 8, sh - 39 - 15};
	}

	private int count() {
		if (mc.player == null) return 0;
		int n = 0;
		var inv = mc.player.getInventory();
		for (int i = 0; i < inv.getContainerSize(); i++) {
			ItemStack s = inv.getItem(i);
			if (s.is(Items.TOTEM_OF_UNDYING)) n += s.getCount();
		}
		return n;
	}

	@Override
	public boolean shouldRender() {
		if (mc.player == null) return false;
		// no health bar in creative/spectator, so nothing to sit between
		if (anchored() && mc.player.getAbilities().invulnerable) return false;
		return !hideWhenNone.on() || count() > 0;
	}

	@Override
	public void render(GuiGraphics g, boolean editor) {
		int n = editor && count() == 0 ? 12 : count();
		String t = String.valueOf(n);
		width = 16;
		height = 18;
		g.renderItem(ICON, 0, 0);
		int tw = mc.font.width(t);
		g.drawString(mc.font, t, 8 - tw / 2 + 1, 10, countColor.color() | 0xFF000000, true);
	}
}
