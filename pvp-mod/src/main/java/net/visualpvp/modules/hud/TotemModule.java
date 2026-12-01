package net.visualpvp.modules.hud;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.visualpvp.hud.HudModule;
import net.visualpvp.hud.HudStyle;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.ui.Theme;
import net.visualpvp.ui.Type;

public class TotemModule extends HudModule {
	private static final ItemStack ICON = new ItemStack(Items.TOTEM_OF_UNDYING);
	private final BoolSetting background = bool("Background", true);
	private final ColorSetting bgColor = color("Background Color", Theme.HUD_BG).visibleWhen(background::on);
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
		int n = count();
		String t = String.valueOf(n);
		width = 30 + Math.round(Type.LABEL.width(t));
		height = 22;
		if (background.on()) HudStyle.panel(g, 0, 0, width, height, bgColor.color());
		g.renderItem(ICON, 4, 3);
		Type.LABEL.draw(g, t, 24, (height - Type.LABEL.cap()) / 2f, n == 0 ? Theme.DANGER : Theme.TEXT);
	}
}
