package net.cpvpessentials.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.ModifyArg;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import com.mojang.blaze3d.vertex.PoseStack;

import net.cpvpessentials.feature.FireTweaks;
import net.cpvpessentials.feature.TotemTweaks;
import net.minecraft.client.renderer.MultiBufferSource;
import net.minecraft.client.renderer.ScreenEffectRenderer;
import net.minecraft.client.renderer.SubmitNodeCollector;
import net.minecraft.client.renderer.texture.TextureAtlasSprite;
import net.minecraft.util.RandomSource;
import net.minecraft.world.item.ItemStack;

/** First person screen effects: the fire overlay (Low Fire / No Fire) and the totem pop animation (Totem Tweaks). */
@Mixin(ScreenEffectRenderer.class)
public abstract class ScreenEffectRendererMixin {
	// ---- No Fire ----------------------------------------------------------------------------------

	@Inject(method = "renderFire", at = @At("HEAD"), cancellable = true)
	private static void cpvpessentials$noFire(PoseStack poseStack, MultiBufferSource bufferSource, TextureAtlasSprite sprite,
			CallbackInfo ci) {
		if (FireTweaks.hideOverlay()) {
			ci.cancel();
		}
	}

	// ---- Low Fire ---------------------------------------------------------------------------------

	@ModifyArg(
			method = "renderFire",
			at = @At(value = "INVOKE", target = "Lcom/mojang/blaze3d/vertex/PoseStack;translate(FFF)V"),
			index = 1)
	private static float cpvpessentials$lowerFire(float y) {
		return y - FireTweaks.lowering();
	}

	@ModifyArg(
			method = "renderFire",
			at = @At(value = "INVOKE", target = "Lcom/mojang/blaze3d/vertex/VertexConsumer;setColor(FFFF)Lcom/mojang/blaze3d/vertex/VertexConsumer;"),
			index = 3)
	private static float cpvpessentials$fireOpacity(float alpha) {
		return alpha * FireTweaks.opacity();
	}

	// ---- Totem Tweaks: pop animation --------------------------------------------------------------

	@Inject(method = "displayItemActivation", at = @At("HEAD"), cancellable = true)
	private void cpvpessentials$hidePopAnimation(ItemStack stack, RandomSource random, CallbackInfo ci) {
		if (!TotemTweaks.showAnimation()) {
			ci.cancel();
		}
	}

	@Inject(
			method = "renderItemActivationAnimation",
			at = @At(value = "INVOKE", target = "Lcom/mojang/blaze3d/vertex/PoseStack;scale(FFF)V", shift = At.Shift.AFTER))
	private void cpvpessentials$scalePopAnimation(PoseStack poseStack, float partialTick, SubmitNodeCollector collector,
			CallbackInfo ci) {
		float scale = TotemTweaks.animationScale();
		if (scale != 1f) {
			poseStack.scale(scale, scale, scale);
		}
	}
}
