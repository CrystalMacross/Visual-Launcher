package net.visualpvp.modules.hud;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.resources.Identifier;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.entity.HumanoidArm;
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

/**
 * Armor display. "Hotbar" style shows the armor in hotbar slots right next to the vanilla hotbar
 * (with the normal durability bars); "Panel" style is a list with durability numbers.
 */
public class ArmorStatusModule extends HudModule {
	private static final EquipmentSlot[] SLOTS = {EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET};
	private static final Identifier HOTBAR = Identifier.withDefaultNamespace("hud/hotbar");
	private static final Identifier[] EMPTY = {
		Identifier.withDefaultNamespace("container/slot/helmet"), Identifier.withDefaultNamespace("container/slot/chestplate"),
		Identifier.withDefaultNamespace("container/slot/leggings"), Identifier.withDefaultNamespace("container/slot/boots")};

	private final ModeSetting style = mode("Style", "Hotbar", "Hotbar", "Panel");
	// hotbar style
	private final ModeSetting side = mode("Side", "Left", "Left", "Right").visibleWhen(this::hotbar);
	private final BoolSetting emptySlots = bool("Show Empty Slots", true).visibleWhen(this::hotbar);
	private final BoolSetting numbers = bool("Durability Numbers", false).visibleWhen(this::hotbar);
	// panel style
	private final ModeSetting layout = mode("Layout", "Vertical", "Vertical", "Horizontal").visibleWhen(() -> !hotbar());
	private final ModeSetting durability = mode("Durability", "Percent", "Percent", "Value", "Hidden");
	private final BoolSetting mainHand = bool("Show Main Hand", true).visibleWhen(() -> !hotbar());
	private final BoolSetting colorCode = bool("Color By Durability", true);
	private final BoolSetting background = bool("Background", false).visibleWhen(() -> !hotbar());
	private final ColorSetting bgColor = color("Background Color", Theme.HUD_BG).visibleWhen(() -> !hotbar() && background.on());

	public ArmorStatusModule() { super("Armor Status", "Armor pieces with durability", true, 0.90, 0.40); }

	private boolean hotbar() { return style.is("Hotbar"); }

	@Override
	public int[] anchoredPosition(int sw, int sh) {
		if (!hotbar()) return null;
		int cx = sw / 2;
		// leave room for the offhand slot on that side
		boolean offhandLeft = mc.player == null || mc.player.getMainArm() == HumanoidArm.RIGHT;
		boolean left = side.is("Left");
		int gap = (left == offhandLeft) ? 29 + 4 : 4;
		int x = left ? cx - 91 - gap - scaledWidth() : cx + 91 + gap;
		return new int[]{x, sh - scaledHeight()};
	}

	private boolean isEmpty() {
		if (mc.player == null) return true;
		for (EquipmentSlot s : SLOTS) if (!mc.player.getItemBySlot(s).isEmpty()) return false;
		return mc.player.getMainHandItem().isEmpty();
	}

	@Override
	public boolean shouldRender() { return hotbar() ? emptySlots.on() || !isEmpty() : !isEmpty(); }

	@Override
	public void render(GuiGraphics g, boolean editor) {
		if (hotbar()) renderHotbar(g, editor);
		else renderPanel(g, editor);
	}

	// ------------------------------------------------------------------ hotbar style

	private void renderHotbar(GuiGraphics g, boolean editor) {
		List<ItemStack> items = new ArrayList<>();
		List<Integer> emptyIdx = new ArrayList<>();
		boolean preview = editor && isEmpty();
		ItemStack[] demo = {new ItemStack(Items.DIAMOND_HELMET), new ItemStack(Items.DIAMOND_CHESTPLATE),
			new ItemStack(Items.DIAMOND_LEGGINGS), new ItemStack(Items.DIAMOND_BOOTS)};
		for (int i = 0; i < SLOTS.length; i++) {
			ItemStack st = preview ? demo[i] : mc.player == null ? ItemStack.EMPTY : mc.player.getItemBySlot(SLOTS[i]);
			if (st.isEmpty() && !emptySlots.on()) continue;
			items.add(st);
			emptyIdx.add(i);
		}
		int n = Math.max(1, items.size());
		int top = numbers.on() ? 9 : 0;
		width = n * 20 + 2;
		height = 22 + top;
		// hotbar frame: left part of the vanilla sprite plus its closing edge
		g.blitSprite(RenderPipelines.GUI_TEXTURED, HOTBAR, 182, 22, 0, 0, 0, top, n * 20 + 1, 22);
		g.blitSprite(RenderPipelines.GUI_TEXTURED, HOTBAR, 182, 22, 181, 0, n * 20 + 1, top, 1, 22);
		for (int i = 0; i < items.size(); i++) {
			ItemStack st = items.get(i);
			int x = 3 + i * 20, y = top + 3;
			if (st.isEmpty()) {
				g.blitSprite(RenderPipelines.GUI_TEXTURED, EMPTY[emptyIdx.get(i)], x, y, 16, 16, 0x66FFFFFF);
				continue;
			}
			g.renderItem(st, x, y);
			g.renderItemDecorations(mc.font, st, x, y);
			if (numbers.on()) {
				String lbl = label(st);
				if (!lbl.isEmpty()) Type.CAPTION.centered(g, lbl, x + 8, 1, labelColor(st));
			}
		}
	}

	// ------------------------------------------------------------------ panel style

	private List<ItemStack> panelItems(boolean editor) {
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

	private void renderPanel(GuiGraphics g, boolean editor) {
		List<ItemStack> list = panelItems(editor);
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
				if (!lbl.isEmpty()) Type.LABEL.draw(g, lbl, pad + 21, y + (16 - Type.LABEL.cap()) / 2f, labelColor(st), !background.on());
			} else {
				int x = pad + i * cellW;
				g.renderItem(st, x + (cellW - 16) / 2, pad);
				if (!lbl.isEmpty()) Type.LABEL.centered(g, lbl, x + cellW / 2f, pad + 19, labelColor(st), !background.on());
			}
		}
	}
}
