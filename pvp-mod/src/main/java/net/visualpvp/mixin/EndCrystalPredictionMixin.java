package net.visualpvp.mixin;

import net.minecraft.world.entity.boss.enderdragon.EndCrystal;
import net.visualpvp.prediction.CrystalPrediction;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(EndCrystal.class)
public abstract class EndCrystalPredictionMixin {
	/** A crystal you already hit can't be targeted again while the server confirms. */
	@Inject(method = "isPickable", at = @At("HEAD"), cancellable = true)
	private void visualpvp$notPickableWhilePending(CallbackInfoReturnable<Boolean> cir) {
		if (CrystalPrediction.isPending((EndCrystal) (Object) this)) cir.setReturnValue(false);
	}
}
