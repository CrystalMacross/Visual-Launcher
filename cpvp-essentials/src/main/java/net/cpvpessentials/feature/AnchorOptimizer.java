package net.cpvpessentials.feature;

import net.cpvpessentials.config.CpvpConfig;
import net.cpvpessentials.mixin.ClientLevelAccessor;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.core.BlockPos;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.RespawnAnchorBlock;
import net.minecraft.world.level.block.state.BlockState;

/**
 * Anchor Optimizer: a charged respawn anchor you blow up disappears on your screen the moment you click it instead of
 * one round trip to the server later, so the next anchor can be placed right away. Charging with glowstone is
 * already predicted by vanilla; the explosion is not.
 *
 * <p>The change happens inside vanilla's own block prediction for the click. If the server does not blow the anchor
 * up after all (wrong dimension, spawn protection, out of reach, ...), its answer to the click puts the anchor back by
 * itself. Nothing extra is sent to the server.
 */
public final class AnchorOptimizer {
	private static boolean repick;

	private AnchorOptimizer() {
	}

	/** Called on the client when the local player uses a respawn anchor without charging it. */
	public static void onUse(BlockState state, Level level, BlockPos pos) {
		if (!CpvpConfig.get().anchorOptimizer || !(level instanceof ClientLevel clientLevel)
				|| state.getValue(RespawnAnchorBlock.CHARGE) == 0) {
			return;
		}
		// Whether anchors work is a dimension rule that 1.21.11 does not send to clients. In vanilla they only work in
		// the Nether; anywhere else a charged anchor blows up when it is used.
		if (Level.NETHER.equals(level.dimension())) {
			return;
		}
		// Only inside the prediction of this click, so that the server can correct it.
		if (!((ClientLevelAccessor) clientLevel).cpvpessentials$predictionHandler().isPredicting()) {
			return;
		}
		level.setBlock(pos, Blocks.AIR.defaultBlockState(), Block.UPDATE_ALL_IMMEDIATE);
		repick = true;
	}

	/** True once after an anchor was removed: the crosshair target has to be updated. */
	public static boolean consumeRepick() {
		boolean value = repick;
		repick = false;
		return value;
	}
}
