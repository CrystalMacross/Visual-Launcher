package net.cpvpessentials.feature;

import net.cpvpessentials.config.CpvpConfig;
import net.minecraft.core.component.DataComponents;
import net.minecraft.world.item.ItemStack;

/** "Low Shield": the shield in your hand is drawn lower in first person. */
public final class ShieldTweaks {
	/** At 100 % the shield is moved this far down (in blocks of the first person view); vanilla holds it at -0.52. */
	private static final float MAX_LOWERING = 0.5f;

	/** How often a shield was drawn lowered (render thread; read by the in-game tests). */
	public static int loweredFrames;

	private ShieldTweaks() {
	}

	/** How far down the item is moved: 0 for everything that is not a shield (or while Low Shield is off). */
	public static float lowering(ItemStack stack) {
		CpvpConfig config = CpvpConfig.get();
		if (!config.lowShield || stack.isEmpty() || !stack.has(DataComponents.BLOCKS_ATTACKS)) {
			return 0f;
		}
		float lowering = config.shieldLowering / 100f * MAX_LOWERING;
		if (lowering > 0f) {
			loweredFrames++;
		}
		return lowering;
	}
}
