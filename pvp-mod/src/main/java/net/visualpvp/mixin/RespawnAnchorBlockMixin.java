package net.visualpvp.mixin;

import net.minecraft.core.BlockPos;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.attribute.EnvironmentAttributes;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.RespawnAnchorBlock;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.BlockHitResult;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.pvp.PredictionModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(RespawnAnchorBlock.class)
public abstract class RespawnAnchorBlockMixin {
	/**
	 * Vanilla only predicts charging. Using a charged anchor where anchors don't work makes it
	 * explode on the server; predict that by clearing the block on the client. This runs inside
	 * vanilla's block prediction, so the server's answer corrects it if needed.
	 */
	@Inject(method = "useWithoutItem", at = @At("HEAD"), cancellable = true)
	private void visualpvp$predictExplosion(BlockState state, Level level, BlockPos pos, Player player, BlockHitResult hit,
		CallbackInfoReturnable<InteractionResult> cir) {
		if (!level.isClientSide() || state.getValue(RespawnAnchorBlock.CHARGE) == 0) return;
		if (!VisualPvP.get(PredictionModule.class).predictAnchors()) return;
		if (level.environmentAttributes().getValue(EnvironmentAttributes.RESPAWN_ANCHOR_WORKS, pos)) return;
		level.setBlock(pos, Blocks.AIR.defaultBlockState(), Block.UPDATE_ALL_IMMEDIATE);
		cir.setReturnValue(InteractionResult.SUCCESS);
	}
}
