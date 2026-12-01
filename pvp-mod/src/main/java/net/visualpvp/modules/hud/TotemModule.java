package net.visualpvp.modules.hud;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.visualpvp.hud.HudModule;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.util.Render2D;

public class TotemModule extends HudModule {
	private static final ItemStack ICON = new ItemStack(Items.TOTEM_OF_UNDYING);
	private final BoolSetting background = bool("Background", true);
	private final ColorSetting bgColor = color("Background Color", 0x90101018);
	private final BoolSetting hideWhenNone = bool("Hide When Zero", false);

	public TotemModule() { super("Totem Counter", "Totems in your inventory", false, 0.005, 0.33); }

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
	public boolean shouldRender() { return !hideWhenNone.on() || count() > 0; }

	@Override
	public void render(GuiGraphics g, boolean editor) {
		String t = String.valueOf(count());
		width = 24 + Render2D.width(t);
		height = 20;
		if (background.on()) Render2D.rounded(g, 0, 0, width, height, 4, bgColor.color());
		g.renderItem(ICON, 2, 2);
		Render2D.text(g, t, 20, 6, 0xFFFFFFFF, true);
	}
}
