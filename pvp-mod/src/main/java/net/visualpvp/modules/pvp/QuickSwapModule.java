package net.visualpvp.modules.pvp;

import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.ModeSetting;

/**
 * Two keys ("Quick Swap A/B" in Controls) that select the first hotbar slot holding the chosen
 * item, the same as pressing that slot's number key.
 */
public class QuickSwapModule extends Module {
	private static final String[] ITEMS = {"Crystal", "Obsidian", "Anchor", "Glowstone", "Pearl", "Totem", "Gapple", "Sword", "Axe"};
	private final ModeSetting itemA = mode("Key A Item", "Crystal", ITEMS);
	private final ModeSetting itemB = mode("Key B Item", "Totem", ITEMS);

	public QuickSwapModule() { super("Quick Swap", "Keys that jump to a hotbar item (bind in Controls)", Category.PVP, true); }

	private boolean matches(ItemStack st, String item) {
		if (st.isEmpty()) return false;
		return switch (item) {
			case "Obsidian" -> st.is(Items.OBSIDIAN);
			case "Anchor" -> st.is(Items.RESPAWN_ANCHOR);
			case "Glowstone" -> st.is(Items.GLOWSTONE);
			case "Pearl" -> st.is(Items.ENDER_PEARL);
			case "Totem" -> st.is(Items.TOTEM_OF_UNDYING);
			case "Gapple" -> st.is(Items.ENCHANTED_GOLDEN_APPLE) || st.is(Items.GOLDEN_APPLE);
			case "Sword" -> BuiltInRegistries.ITEM.getKey(st.getItem()).getPath().endsWith("_sword");
			case "Axe" -> BuiltInRegistries.ITEM.getKey(st.getItem()).getPath().endsWith("_axe");
			default -> st.is(Items.END_CRYSTAL);
		};
	}

	/** Select the first hotbar slot with the item of key A or B. */
	public void swap(boolean b) {
		if (mc.player == null || mc.screen != null) return;
		String item = (b ? itemB : itemA).get();
		var inv = mc.player.getInventory();
		for (int i = 0; i < 9; i++) {
			if (matches(inv.getItem(i), item)) {
				inv.setSelectedSlot(i);
				return;
			}
		}
	}
}
