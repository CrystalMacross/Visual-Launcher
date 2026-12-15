package net.cpvpessentials.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import com.mojang.blaze3d.vertex.PoseStack;

import net.cpvpessentials.feature.ShieldTweaks;
import net.minecraft.client.renderer.FirstPersonHandsAndItemsRenderer;
import net.minecraft.client.renderer.SubmitNodeCollector;
import net.minecraft.client.renderer.state.level.FirstPersonHandsAndItemsRenderState;
import net.minecraft.client.renderer.state.level.PlayerRenderState;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.item.ItemStack;

/**
 * "Low Shield" (26.4): moves a shield in your hand down. The pose is restored by the popPose at the end of the
 * method. (The class keeps the name it has on 1.21.11, where the renderer is called ItemInHandRenderer.)
 */
@Mixin(FirstPersonHandsAndItemsRenderer.class)
public abstract class ItemInHandRendererMixin {
	@Inject(
			method = "submitArmWithItem",
			at = @At(value = "INVOKE", target = "Lcom/mojang/blaze3d/vertex/PoseStack;pushPose()V", shift = At.Shift.AFTER, ordinal = 0))
	private void cpvpessentials$lowerShield(PlayerRenderState playerState, FirstPersonHandsAndItemsRenderState state,
			float partialTicks, float xRot, InteractionHand hand, float attack, ItemStack stack, float inverseArmHeight,
			PoseStack poseStack, SubmitNodeCollector collector, int light, CallbackInfo ci) {
		float lowering = ShieldTweaks.lowering(stack);
		if (lowering != 0f) {
			poseStack.translate(0f, -lowering, 0f);
		}
	}
}
