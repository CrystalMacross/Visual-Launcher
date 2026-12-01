package net.visualpvp.modules.hud;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.visualpvp.hud.HudModule;
import net.visualpvp.hud.HudStyle;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.setting.ModeSetting;
import net.visualpvp.ui.Theme;
import net.visualpvp.ui.Type;

import java.util.ArrayList;
import java.util.List;

public class ArmorStatusModule extends HudModule {
	private static final EquipmentSlot[] SLOTS = {EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET};
	private final ModeSetting layout = mode("Layout", "Vertical", "Vertical", "Horizontal");
	private final ModeSetting durability = mode("Durability", "Percent", "Percent", "Value", "Hidden");
	private final BoolSetting mainHand = bool("Show Main Hand", true);
	private final BoolSetting colorCode = bool("Color By Durability", true);
	private final BoolSetting background = bool("Background", true);
	private final ColorSetting bgColor = color("Background Color", Theme.HUD_BG).visibleWhen(background::on);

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
		if (!colorCode.on() || !st.isDamageableItem()) return Theme.TEXT;
		float f = (st.getMaxDamage() - st.getDamageValue()) / (float) st.getMaxDamage();
		if (f > 0.6f) return Theme.SUCCESS;
		if (f > 0.3f) return Theme.WARNING;
		return Theme.DANGER;
	}

	@Override
	public void render(GuiGraphics g, boolean editor) {
		List<ItemStack> list = items(editor);
		boolean vertical = layout.is("Vertical");
		float maxLabel = 0;
		for (ItemStack st : list) maxLabel = Math.max(maxLabel, Type.LABEL.width(label(st)));
		int pad = background.on() ? 4 : 0;
		int cellW = vertical ? 16 + (maxLabel > 0 ? Math.round(maxLabel) + 5 : 0) : Math.max(18, Math.round(maxLabel) + 4);
		int cellH = vertical ? 18 : 28;
		if (list.isEmpty()) { width = 20; height = 18; return; }
		width = vertical ? cellW + pad * 2 : list.size() * cellW + pad * 2;
		height = vertical ? list.size() * cellH + pad * 2 - 2 : cellH + pad;
		if (background.on()) HudStyle.panel(g, 0, 0, width, height, bgColor.color());
		for (int i = 0; i < list.size(); i++) {
			ItemStack st = list.get(i);
			String lbl = label(st);
			if (vertical) {
				int y = pad + i * cellH;
				g.renderItem(st, pad, y);
				if (!lbl.isEmpty()) Type.LABEL.draw(g, lbl, pad + 21, y + (16 - Type.LABEL.cap()) / 2f, labelColor(st));
			} else {
				int x = pad + i * cellW;
				g.renderItem(st, x + (cellW - 16) / 2, pad);
				if (!lbl.isEmpty()) Type.LABEL.centered(g, lbl, x + cellW / 2f, pad + 19, labelColor(st));
			}
		}
	}
}
