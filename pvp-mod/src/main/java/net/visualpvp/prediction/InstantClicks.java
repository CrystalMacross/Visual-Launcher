package net.visualpvp.prediction;

import com.mojang.blaze3d.platform.InputConstants;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.Options;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.network.protocol.game.ServerboundPlayerActionPacket;
import net.minecraft.world.entity.boss.enderdragon.EndCrystal;
import net.minecraft.world.item.Items;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.EntityHitResult;
import net.minecraft.world.phys.HitResult;
import net.visualpvp.mixin.KeyMappingPredictionAccessor;
import net.visualpvp.mixin.MinecraftPredictionAccessor;
import net.visualpvp.modules.pvp.PredictionModule;

/**
 * Handles a crystal hit, a crystal placement on obsidian/bedrock or a right-click on a respawn
 * anchor the moment the button is pressed instead of at the next client tick (up to 50 ms later).
 * Every other click stays vanilla. Exactly one action per real click, right-click cadence unchanged.
 */
public final class InstantClicks {
	private static boolean running;

	private InstantClicks() {}

	public static void onKeyPressed(InputConstants.Key key) {
		if (running) return;
		boolean crystals = crystalsOn(), anchors = anchorsOn();
		if (!crystals && !anchors) return;
		Minecraft mc = Minecraft.getInstance();
		Options o = mc.options;
		if (o == null) return;
		boolean attack = boundTo(o.keyAttack, key);
		boolean use = boundTo(o.keyUse, key);
		if (attack == use) return;
		LocalPlayer player = mc.player;
		if (player == null || mc.level == null || mc.gameMode == null || mc.screen != null || mc.getOverlay() != null
			|| mc.isPaused() || !mc.level.tickRateManager().runsNormally()) return;
		if (player.isSpectator() || player.isUsingItem() || player.isHandsBusy()) return;
		if (o.keySaveHotbarActivator.isDown() || o.keyLoadHotbarActivator.isDown()) return;
		KeyMapping self = attack ? o.keyAttack : o.keyUse;
		if (clicks(self) != 1) return;
		if (use && clicks(o.keyAttack) > 0) return;
		// anything else queued this tick keeps vanilla ordering
		if (clicks(o.keyInventory) > 0 || clicks(o.keySocialInteractions) > 0 || clicks(o.keyAdvancements) > 0
			|| clicks(o.keyQuickActions) > 0 || clicks(o.keyDrop) > 0 || clicks(o.keyChat) > 0 || clicks(o.keyCommand) > 0) return;

		mc.gameRenderer.pick(1.0F);
		if (!inScope(mc, attack, false)) return;
		running = true;
		try {
			if (applyQueuedHotbarAndSwap(mc, o)) mc.gameRenderer.pick(1.0F);
			if (!inScope(mc, attack, true)) return;
			self.consumeClick();
			MinecraftPredictionAccessor game = (MinecraftPredictionAccessor) mc;
			if (attack) {
				game.visualpvp$startAttack();
			} else {
				boolean willUse = !mc.gameMode.isDestroying();
				game.visualpvp$startUseItem();
				// the next tick decrements the delay once more than vanilla would see: keep the cadence
				if (willUse && game.visualpvp$getRightClickDelay() == 4) game.visualpvp$setRightClickDelay(5);
			}
		} finally {
			running = false;
		}
	}

	private static boolean crystalsOn() {
		PredictionModule m = CrystalPrediction.module();
		return m.crystalsActive() && m.crystalClicks.on();
	}

	private static boolean anchorsOn() {
		PredictionModule m = CrystalPrediction.module();
		return m.anchorsActive() && m.anchorClicks.on();
	}

	private static boolean inScope(Minecraft mc, boolean attack, boolean checkHands) {
		HitResult hit = mc.hitResult;
		if (attack) {
			return crystalsOn() && hit instanceof EntityHitResult e && e.getEntity() instanceof EndCrystal c
				&& !c.isRemoved() && !CrystalPrediction.isPending(c) && !CrystalPrediction.isPredicted(c);
		}
		if (!(hit instanceof BlockHitResult b) || hit.getType() != HitResult.Type.BLOCK) return false;
		BlockState state = mc.level.getBlockState(b.getBlockPos());
		if (state.is(Blocks.RESPAWN_ANCHOR)) return anchorsOn() && !AnchorPrediction.isHidden(b.getBlockPos());
		if (!crystalsOn() || !(state.is(Blocks.OBSIDIAN) || state.is(Blocks.BEDROCK))) return false;
		return !checkHands || mc.player.getMainHandItem().is(Items.END_CRYSTAL) || mc.player.getOffhandItem().is(Items.END_CRYSTAL);
	}

	/** Apply hotbar-slot and hand-swap presses from this tick first, so the click uses the right item. */
	private static boolean applyQueuedHotbarAndSwap(Minecraft mc, Options o) {
		boolean changed = false;
		for (int i = 0; i < 9; i++) {
			if (o.keyHotbarSlots[i].consumeClick()) {
				mc.player.getInventory().setSelectedSlot(i);
				changed = true;
			}
		}
		while (o.keySwapOffhand.consumeClick()) {
			mc.getConnection().send(new ServerboundPlayerActionPacket(ServerboundPlayerActionPacket.Action.SWAP_ITEM_WITH_OFFHAND, BlockPos.ZERO, Direction.DOWN));
			changed = true;
		}
		return changed;
	}

	private static boolean boundTo(KeyMapping mapping, InputConstants.Key key) {
		return key.equals(((KeyMappingPredictionAccessor) mapping).visualpvp$getKey());
	}

	private static int clicks(KeyMapping mapping) {
		return ((KeyMappingPredictionAccessor) mapping).visualpvp$getClickCount();
	}
}
