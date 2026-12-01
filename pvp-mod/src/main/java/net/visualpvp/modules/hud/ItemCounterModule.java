package net.visualpvp.modules.hud;

import net.minecraft.world.item.Item;
import net.minecraft.world.item.Items;
import net.visualpvp.hud.TextHudModule;
import net.visualpvp.setting.ModeSetting;

/** Counts one useful PvP item in your inventory. */
public class ItemCounterModule extends TextHudModule {
	private final ModeSetting item = mode("Item", "Crystal", "Crystal", "Anchor", "Pearl", "Totem", "Gapple");

	public ItemCounterModule() { super("Item Counter", "Count crystals, anchors, pearls, totems or gapples", true, 0.005, 0.5); }

	private Item target() {
		return switch (item.get()) {
			case "Anchor" -> Items.RESPAWN_ANCHOR;
			case "Pearl" -> Items.ENDER_PEARL;
			case "Totem" -> Items.TOTEM_OF_UNDYING;
			case "Gapple" -> Items.ENCHANTED_GOLDEN_APPLE;
			default -> Items.END_CRYSTAL;
		};
	}

	private int count() {
		if (mc.player == null) return 0;
		Item target = target();
		int n = 0;
		var inv = mc.player.getInventory();
		for (int i = 0; i < inv.getContainerSize(); i++) {
			var s = inv.getItem(i);
			if (s.is(target)) n += s.getCount();
		}
		return n;
	}

	@Override
	protected String getText(boolean editor) {
		return item.get() + "  " + (editor ? 12 : count());
	}
}
