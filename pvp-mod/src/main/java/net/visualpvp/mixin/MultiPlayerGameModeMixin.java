package net.visualpvp.mixin;

import net.minecraft.client.multiplayer.MultiPlayerGameMode;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.GameType;
import net.minecraft.world.phys.EntityHitResult;
import net.visualpvp.prediction.CrystalPrediction;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/** Predicted (client-only) crystals are never sent to the server; real hits start the removal prediction. */
@Mixin(MultiPlayerGameMode.class)
public abstract class MultiPlayerGameModeMixin {
	@Shadow private GameType localPlayerMode;

	@Inject(method = "attack", at = @At("HEAD"), cancellable = true)
	private void visualpvp$noAttackOnPrediction(Player player, Entity entity, CallbackInfo ci) {
		if (CrystalPrediction.isPredicted(entity)) ci.cancel();
	}

	@Inject(method = "attack", at = @At("TAIL"))
	private void visualpvp$afterAttack(Player player, Entity entity, CallbackInfo ci) {
		if (localPlayerMode != GameType.SPECTATOR) CrystalPrediction.onPlayerAttack(entity);
	}

	@Inject(method = "interact", at = @At("HEAD"), cancellable = true)
	private void visualpvp$noInteract(Player player, Entity entity, InteractionHand hand, CallbackInfoReturnable<InteractionResult> cir) {
		if (CrystalPrediction.isPredicted(entity)) cir.setReturnValue(InteractionResult.PASS);
	}

	@Inject(method = "interactAt", at = @At("HEAD"), cancellable = true)
	private void visualpvp$noInteractAt(Player player, Entity entity, EntityHitResult hit, InteractionHand hand, CallbackInfoReturnable<InteractionResult> cir) {
		if (CrystalPrediction.isPredicted(entity)) cir.setReturnValue(InteractionResult.PASS);
	}

	@Inject(method = "handlePickItemFromEntity", at = @At("HEAD"), cancellable = true)
	private void visualpvp$noPick(Entity entity, boolean includeData, CallbackInfo ci) {
		if (CrystalPrediction.isPredicted(entity)) ci.cancel();
	}
}
