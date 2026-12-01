package net.visualpvp.modules.hud;

import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.item.ItemStack;
import net.visualpvp.hud.TextHudModule;
import net.visualpvp.setting.SliderSetting;

/** Shows the armor piece that is about to break. Hidden while everything is above the threshold. */
public class ArmorWarningModule extends TextHudModule {
	private static final EquipmentSlot[] SLOTS = {EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET};
	private static final String[] NAMES = {"Helmet", "Chestplate", "Leggings", "Boots"};
	private final SliderSetting threshold = slider("Warn Below", 15, 1, 50, 1, "%");

	public ArmorWarningModule() { super("Armor Warning", "Warns when a piece is about to break", true, 0.5, 0.45); }

	private String lowest() {
		if (mc.player == null) return null;
		String best = null;
		int bestPct = 101;
		for (int i = 0; i < SLOTS.length; i++) {
			ItemStack st = mc.player.getItemBySlot(SLOTS[i]);
			if (st.isEmpty() || !st.isDamageableItem()) continue;
			int pct = (st.getMaxDamage() - st.getDamageValue()) * 100 / st.getMaxDamage();
			if (pct < threshold.i() && pct < bestPct) {
				bestPct = pct;
				best = NAMES[i] + " " + pct + "%";
			}
		}
		return best;
	}

	@Override
	public boolean shouldRender() { return lowest() != null; }

	@Override
	protected String getText(boolean editor) {
		if (editor) return "Boots 9%";
		String s = lowest();
		return s == null ? "" : s;
	}
}
