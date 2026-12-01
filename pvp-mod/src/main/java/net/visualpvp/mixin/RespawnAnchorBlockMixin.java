package net.visualpvp.mixin;

import net.minecraft.client.Minecraft;
import net.minecraft.core.BlockPos;
import net.minecraft.util.RandomSource;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.RespawnAnchorBlock;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.BlockHitResult;
import net.visualpvp.prediction.AnchorPrediction;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(RespawnAnchorBlock.class)
public abstract class RespawnAnchorBlockMixin {
	@Inject(method = "charge", at = @At("TAIL"))
	private static void visualpvp$instantChargeSound(Entity entity, Level level, BlockPos pos, BlockState state, CallbackInfo ci) {
		if (level.isClientSide() && entity != null && entity == Minecraft.getInstance().player) AnchorPrediction.onClientCharge(level, pos);
	}

	@Inject(method = "useWithoutItem", at = @At("HEAD"))
	private void visualpvp$predictDetonation(BlockState state, Level level, BlockPos pos, Player player, BlockHitResult hit,
		CallbackInfoReturnable<InteractionResult> cir) {
		if (level.isClientSide() && player == Minecraft.getInstance().player && state.getValue(RespawnAnchorBlock.CHARGE) > 0) {
			AnchorPrediction.onClientDetonate(level, pos);
		}
	}

	@Inject(method = "animateTick", at = @At("HEAD"), cancellable = true)
	private void visualpvp$noGlowWhileHidden(BlockState state, Level level, BlockPos pos, RandomSource random, CallbackInfo ci) {
		if (level.isClientSide() && AnchorPrediction.isHidden(pos)) ci.cancel();
	}
}
