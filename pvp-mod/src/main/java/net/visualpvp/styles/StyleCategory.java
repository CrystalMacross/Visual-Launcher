package net.visualpvp.styles;

import net.minecraft.world.item.Item;
import net.minecraft.world.item.Items;

import java.util.List;
import java.util.function.Predicate;

/** The item groups a style can be picked for, in display order. */
public enum StyleCategory {
	SWORD("Sword", Items.DIAMOND_SWORD, n -> n.endsWith("_sword"),
		List.of("item/netherite_sword.png", "item/diamond_sword.png", "item/iron_sword.png", "item/golden_sword.png", "item/stone_sword.png", "item/wooden_sword.png"), null),
	CRYSTAL("Crystal", Items.END_CRYSTAL, n -> n.startsWith("end_crystal"),
		List.of("item/end_crystal.png", "entity/end_crystal/end_crystal.png"), null),
	OBSIDIAN("Obsidian", Items.OBSIDIAN, n -> n.equals("obsidian"), List.of("block/obsidian.png"), List.of("block/obsidian.png")),
	ANCHOR("Anchor", Items.RESPAWN_ANCHOR, n -> n.startsWith("respawn_anchor"),
		List.of("block/respawn_anchor_top.png", "block/respawn_anchor_top_off.png"), List.of("block/respawn_anchor_side4.png", "block/respawn_anchor_side0.png")),
	GLOWSTONE("Glowstone", Items.GLOWSTONE, n -> n.equals("glowstone"), List.of("block/glowstone.png"), List.of("block/glowstone.png")),
	TOTEM("Totem", Items.TOTEM_OF_UNDYING, n -> n.startsWith("totem_of_undying"), List.of("item/totem_of_undying.png"), null),
	PEARL("Pearl", Items.ENDER_PEARL, n -> n.startsWith("ender_pearl"), List.of("item/ender_pearl.png"), null),
	GAPS("Gaps", Items.ENCHANTED_GOLDEN_APPLE, n -> n.equals("golden_apple") || n.equals("enchanted_golden_apple"),
		List.of("item/enchanted_golden_apple.png", "item/golden_apple.png"), null),
	SHIELD("Shield", Items.SHIELD, n -> n.startsWith("shield"),
		List.of("item/shield.png", "entity/shield_base_nopattern.png", "entity/shield/shield_base_nopattern.png", "entity/shield_base.png"), null);

	public final String title;
	public final Item icon;
	/** Matches a file's base name (no folder, no extension). */
	private final Predicate<String> names;
	/** Preview texture candidates: the item sprite, or a block's top face. */
	public final List<String> preview;
	/** Side face candidates for blocks (drawn as a cube), null for flat items. */
	public final List<String> side;

	StyleCategory(String title, Item icon, Predicate<String> names, List<String> preview, List<String> side) {
		this.title = title;
		this.icon = icon;
		this.names = names;
		this.preview = preview;
		this.side = side;
	}

	public boolean isBlock() { return side != null; }

	public boolean matches(String baseName) { return names.test(baseName); }
}
