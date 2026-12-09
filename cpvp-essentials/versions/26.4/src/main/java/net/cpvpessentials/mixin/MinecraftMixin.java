package net.cpvpessentials.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

import net.cpvpessentials.feature.AnchorOptimizer;
import net.cpvpessentials.feature.CrystalOptimizer;
import net.minecraft.client.Minecraft;

/**
 * Crystal and Anchor Optimizer: after a crystal or anchor was removed on the client, the crosshair target is updated
 * at once. A right click in the same tick then already places the next crystal or anchor.
 */
@Mixin(Minecraft.class)
public abstract class MinecraftMixin {
	@Shadow
	private void pick(float partialTicks) {
		throw new AssertionError();
	}

	@Inject(method = "startAttack", at = @At("RETURN"))
	private void cpvpessentials$afterAttack(CallbackInfoReturnable<Boolean> cir) {
		if (CrystalOptimizer.consumeRepick()) {
			this.pick(1.0F);
		}
	}

	@Inject(method = "startUseItem", at = @At("RETURN"))
	private void cpvpessentials$afterUse(CallbackInfo ci) {
		if (AnchorOptimizer.consumeRepick()) {
			this.pick(1.0F);
		}
	}
}
