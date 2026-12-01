package net.visualpvp.mixin;

import net.minecraft.client.Minecraft;
import net.visualpvp.prediction.CrystalPrediction;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.ModifyVariable;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(Minecraft.class)
public abstract class MinecraftPredictionMixin {
	@Inject(method = "startAttack", at = @At("HEAD"))
	private void visualpvp$attackPress(CallbackInfoReturnable<Boolean> cir) {
		CrystalPrediction.onAttackPress();
	}

	/** No accidental mining of the obsidian below a crystal you just broke while holding attack. */
	@ModifyVariable(method = "continueAttack", at = @At("HEAD"), argsOnly = true)
	private boolean visualpvp$noMiningAfterCrystalHit(boolean held) {
		return CrystalPrediction.filterHeldAttack(held);
	}
}
