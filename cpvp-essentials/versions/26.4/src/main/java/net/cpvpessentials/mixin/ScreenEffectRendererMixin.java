package net.cpvpessentials.mixin;

import org.joml.Matrix4f;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.ModifyArg;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import com.mojang.blaze3d.vertex.PoseStack;
import com.mojang.blaze3d.vertex.VertexConsumer;

import net.cpvpessentials.feature.FireTweaks;
import net.cpvpessentials.feature.TotemTweaks;
import net.minecraft.client.renderer.ScreenEffectRenderer;
import net.minecraft.client.renderer.SubmitNodeCollector;
import net.minecraft.client.renderer.state.level.PlayerRenderState;
import net.minecraft.client.renderer.texture.TextureAtlasSprite;
import net.minecraft.util.ARGB;

/**
 * First person screen effects (Minecraft 26.4): the fire overlay (Low Fire / No Fire) and the totem pop animation
 * (Totem Tweaks).
 */
@Mixin(ScreenEffectRenderer.class)
public abstract class ScreenEffectRendererMixin {
	// ---- No Fire ----------------------------------------------------------------------------------

	@Inject(method = "submitFire", at = @At("HEAD"), cancellable = true)
	private static void cpvpessentials$noFire(PoseStack poseStack, SubmitNodeCollector collector, TextureAtlasSprite sprite,
			CallbackInfo ci) {
		if (FireTweaks.hideOverlay()) {
			ci.cancel();
		}
	}

	// ---- Low Fire ---------------------------------------------------------------------------------

	/** Both fire quads are built here, each with a fresh matrix: moving it down lowers the fire. */
	@Inject(method = "buildFireQuad", at = @At("HEAD"))
	private static void cpvpessentials$lowerFire(TextureAtlasSprite sprite, VertexConsumer builder, Matrix4f pose,
			CallbackInfo ci) {
		float lowering = FireTweaks.lowering();
		if (lowering != 0f) {
			pose.translateLocal(0f, -lowering, 0f);
		}
	}

	@ModifyArg(
			method = "buildFireQuad",
			at = @At(value = "INVOKE", target = "Lnet/minecraft/client/renderer/ScreenEffectRenderer;buildSpriteQuad(Lcom/mojang/blaze3d/vertex/VertexConsumer;Lorg/joml/Matrix4f;Lnet/minecraft/client/renderer/texture/TextureAtlasSprite;FFFFFI)V"),
			index = 8)
	private static int cpvpessentials$fireOpacity(int color) {
		float opacity = FireTweaks.opacity();
		if (opacity >= 1f) {
			return color;
		}
		return ARGB.color(Math.round(ARGB.alpha(color) * opacity), color);
	}

	// ---- Totem Tweaks: pop animation --------------------------------------------------------------

	@Inject(method = "renderItemActivationAnimation", at = @At("HEAD"), cancellable = true)
	private void cpvpessentials$hidePopAnimation(PlayerRenderState playerRenderState, PoseStack poseStack, float partialTicks,
			SubmitNodeCollector collector, CallbackInfo ci) {
		if (!TotemTweaks.showAnimation()) {
			ci.cancel();
		}
	}

	@Inject(
			method = "renderItemActivationAnimation",
			at = @At(value = "INVOKE", target = "Lcom/mojang/blaze3d/vertex/PoseStack;scale(FFF)V", shift = At.Shift.AFTER))
	private void cpvpessentials$scalePopAnimation(PlayerRenderState playerRenderState, PoseStack poseStack, float partialTicks,
			SubmitNodeCollector collector, CallbackInfo ci) {
		float scale = TotemTweaks.animationScale();
		if (scale != 1f) {
			poseStack.scale(scale, scale, scale);
		}
	}
}
