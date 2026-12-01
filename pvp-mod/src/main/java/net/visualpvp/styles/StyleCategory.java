package net.visualpvp.styles;

import net.minecraft.world.item.Item;
import net.minecraft.world.item.Items;

import java.util.function.Predicate;

/** The item groups a style can be picked for, in display order. */
public enum StyleCategory {
	SWORD("Sword", Items.DIAMOND_SWORD, n -> n.endsWith("_sword")),
	CRYSTAL("Crystal", Items.END_CRYSTAL, n -> n.startsWith("end_crystal")),
	OBSIDIAN("Obsidian", Items.OBSIDIAN, n -> n.equals("obsidian")),
	ANCHOR("Anchor", Items.RESPAWN_ANCHOR, n -> n.startsWith("respawn_anchor")),
	GLOWSTONE("Glowstone", Items.GLOWSTONE, n -> n.equals("glowstone")),
	TOTEM("Totem", Items.TOTEM_OF_UNDYING, n -> n.startsWith("totem_of_undying")),
	PEARL("Pearl", Items.ENDER_PEARL, n -> n.startsWith("ender_pearl")),
	GAPS("Gaps", Items.ENCHANTED_GOLDEN_APPLE, n -> n.equals("golden_apple") || n.equals("enchanted_golden_apple")),
	SHIELD("Shield", Items.SHIELD, n -> n.startsWith("shield"));

	public final String title;
	public final Item icon;
	/** Matches a file's base name (no folder, no extension). */
	private final Predicate<String> names;

	StyleCategory(String title, Item icon, Predicate<String> names) {
		this.title = title;
		this.icon = icon;
		this.names = names;
	}

	public boolean matches(String baseName) { return names.test(baseName); }
}
