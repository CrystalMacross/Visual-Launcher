package net.visualpvp.mixin;

import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.core.BlockPos;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.boss.enderdragon.EndCrystal;
import net.minecraft.world.level.block.state.BlockState;
import net.visualpvp.prediction.AnchorPrediction;
import net.visualpvp.prediction.CrystalPrediction;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(ClientLevel.class)
public abstract class ClientLevelPredictionMixin {
	@Inject(method = "addEntity", at = @At("HEAD"))
	private void visualpvp$serverCrystalArrived(Entity entity, CallbackInfo ci) {
		if (entity instanceof EndCrystal crystal && crystal.getId() >= 0) {
			CrystalPrediction.onServerCrystalAdded((ClientLevel) (Object) this, crystal);
		}
	}

	@Inject(method = "setServerVerifiedBlockState", at = @At("HEAD"))
	private void visualpvp$serverBlock(BlockPos pos, BlockState state, int flags, CallbackInfo ci) {
		AnchorPrediction.onServerBlockUpdate(pos, state);
	}
}
