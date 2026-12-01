package net.visualpvp.modules.hud;

import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.visualpvp.hud.TextHudModule;

/** Seconds until the next ender pearl can be thrown (pearls have a 1 s cooldown). */
public class PearlCooldownModule extends TextHudModule {
	public PearlCooldownModule() { super("Pearl Cooldown", "When you can throw the next ender pearl", true, 0.005, 0.6); }

	@Override
	protected String getText(boolean editor) {
		if (editor) return "Pearl 0.6s";
		if (mc.player == null) return "";
		ItemStack pearl = new ItemStack(Items.ENDER_PEARL);
		if (!mc.player.getCooldowns().isOnCooldown(pearl)) return "Pearl ready";
		float remaining = mc.player.getCooldowns().getCooldownPercent(pearl, 0f);
		return String.format(java.util.Locale.ROOT, "Pearl %.1fs", remaining * 1.0f);
	}
}
