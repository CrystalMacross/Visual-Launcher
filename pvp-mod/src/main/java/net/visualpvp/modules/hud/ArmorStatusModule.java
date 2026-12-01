package net.visualpvp.modules.hud;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.visualpvp.hud.HudModule;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.setting.ModeSetting;
import net.visualpvp.util.Render2D;

import java.util.ArrayList;
import java.util.List;

public class ArmorStatusModule extends HudModule {
	private static final EquipmentSlot[] SLOTS = {EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET};
	private final ModeSetting layout = mode("Layout", "Vertical", "Vertical", "Horizontal");
	private final ModeSetting durability = mode("Durability", "Percent", "Percent", "Value", "Hidden");
	private final BoolSetting mainHand = bool("Show Main Hand", true);
	private final BoolSetting colorCode = bool("Color By Durability", true);
	private final BoolSetting background = bool("Background", false);
	private final ColorSetting bgColor = color("Background Color", 0x90101018).visibleWhen(background::on);

	public ArmorStatusModule() { super("Armor Status", "Armor pieces with durability", true, 0.90, 0.40); }

	private List<ItemStack> items(boolean editor) {
		List<ItemStack> list = new ArrayList<>();
		if (mc.player == null || editor && isEmpty()) {
			list.add(new ItemStack(Items.DIAMOND_HELMET));
			list.add(new ItemStack(Items.DIAMOND_CHESTPLATE));
			list.add(new ItemStack(Items.DIAMOND_LEGGINGS));
			list.add(new ItemStack(Items.DIAMOND_BOOTS));
			if (mainHand.on()) list.add(new ItemStack(Items.DIAMOND_SWORD));
			return list;
		}
		for (EquipmentSlot s : SLOTS) {
			ItemStack st = mc.player.getItemBySlot(s);
			if (!st.isEmpty()) list.add(st);
		}
		if (mainHand.on() && !mc.player.getMainHandItem().isEmpty()) list.add(mc.player.getMainHandItem());
		return list;
	}

	private boolean isEmpty() {
		if (mc.player == null) return true;
		for (EquipmentSlot s : SLOTS) if (!mc.player.getItemBySlot(s).isEmpty()) return false;
		return mc.player.getMainHandItem().isEmpty();
	}

	@Override
	public boolean shouldRender() { return !isEmpty(); }

	private String label(ItemStack st) {
		if (durability.is("Hidden")) return "";
		if (st.isDamageableItem()) {
			int left = st.getMaxDamage() - st.getDamageValue();
			return durability.is("Percent") ? (left * 100 / st.getMaxDamage()) + "%" : String.valueOf(left);
		}
		return st.getCount() > 1 ? String.valueOf(st.getCount()) : "";
	}

	private int labelColor(ItemStack st) {
		if (!colorCode.on() || !st.isDamageableItem()) return 0xFFFFFFFF;
		float f = (st.getMaxDamage() - st.getDamageValue()) / (float) st.getMaxDamage();
		if (f > 0.6f) return 0xFF55FF55;
		if (f > 0.3f) return 0xFFFFDD55;
		return 0xFFFF5555;
	}

	@Override
	public void render(GuiGraphics g, boolean editor) {
		List<ItemStack> list = items(editor);
		boolean vertical = layout.is("Vertical");
		int maxLabel = 0;
		for (ItemStack st : list) maxLabel = Math.max(maxLabel, Render2D.width(label(st)));
		int cellW = vertical ? 18 + (maxLabel > 0 ? maxLabel + 3 : 0) : Math.max(18, maxLabel + 2);
		int cellH = vertical ? 17 : 28;
		width = vertical ? cellW + 4 : list.size() * (cellW + 2) + 2;
		height = vertical ? list.size() * cellH + 2 : cellH;
		if (list.isEmpty()) { width = 20; height = 18; return; }
		if (background.on()) Render2D.rounded(g, 0, 0, width, height, 4, bgColor.color());
		for (int i = 0; i < list.size(); i++) {
			ItemStack st = list.get(i);
			String lbl = label(st);
			if (vertical) {
				int y = 1 + i * cellH;
				g.renderItem(st, 2, y);
				if (!lbl.isEmpty()) Render2D.text(g, lbl, 21, y + 5, labelColor(st), true);
			} else {
				int x = 2 + i * (cellW + 2);
				g.renderItem(st, x + (cellW - 16) / 2, 1);
				if (!lbl.isEmpty()) Render2D.centered(g, lbl, x + cellW / 2, 19, labelColor(st), true);
			}
		}
	}
}
