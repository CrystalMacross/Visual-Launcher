package net.visualpvp.mixin;

import net.minecraft.client.renderer.chunk.RenderSectionRegion;
import net.minecraft.core.BlockPos;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockState;
import net.visualpvp.prediction.AnchorPrediction;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/** Chunk meshing sees a hidden anchor as air, so it disappears from the world rendering only. */
@Mixin(RenderSectionRegion.class)
public abstract class RenderSectionRegionMixin {
	@Inject(method = "getBlockState", at = @At("HEAD"), cancellable = true)
	private void visualpvp$hideAnchor(BlockPos pos, CallbackInfoReturnable<BlockState> cir) {
		if (AnchorPrediction.isHidden(pos.asLong())) cir.setReturnValue(Blocks.AIR.defaultBlockState());
	}
}
