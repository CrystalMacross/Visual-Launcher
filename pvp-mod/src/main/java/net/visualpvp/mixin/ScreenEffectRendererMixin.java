package net.visualpvp.mixin;

import net.minecraft.client.renderer.ScreenEffectRenderer;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.pvp.LowFireModule;
import net.visualpvp.modules.visual.TotemTweaksModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.ModifyArg;
import org.spongepowered.asm.mixin.injection.ModifyArgs;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.invoke.arg.Args;

@Mixin(ScreenEffectRenderer.class)
public abstract class ScreenEffectRendererMixin {
	@ModifyArg(method = "renderFire", at = @At(value = "INVOKE", target = "Lcom/mojang/blaze3d/vertex/PoseStack;translate(FFF)V"), index = 1)
	private static float visualpvp$lowFire(float y) {
		LowFireModule m = VisualPvP.get(LowFireModule.class);
		return m.isEnabled() ? y - m.height.f() : y;
	}

	/** Totem pop size. */
	@ModifyArgs(method = "renderItemActivationAnimation", at = @At(value = "INVOKE", target = "Lcom/mojang/blaze3d/vertex/PoseStack;scale(FFF)V"))
	private void visualpvp$popSize(Args args) {
		if (!TotemTweaksModule.active()) return;
		float s = TotemTweaksModule.get().scale();
		args.set(0, (float) args.get(0) * s);
		args.set(1, (float) args.get(1) * s);
		args.set(2, (float) args.get(2) * s);
	}

	/** Mark the pop item while it is submitted, so its layers can be drawn translucent. */
	@Inject(method = "renderItemActivationAnimation", at = @At(value = "INVOKE",
		target = "Lnet/minecraft/client/renderer/item/ItemStackRenderState;submit(Lcom/mojang/blaze3d/vertex/PoseStack;Lnet/minecraft/client/renderer/SubmitNodeCollector;III)V"))
	private void visualpvp$popStart(CallbackInfo ci) {
		TotemTweaksModule.renderingPop = TotemTweaksModule.active() && TotemTweaksModule.get().opacity() < 0.999f;
	}

	@Inject(method = "renderItemActivationAnimation", at = @At(value = "INVOKE", shift = At.Shift.AFTER,
		target = "Lnet/minecraft/client/renderer/item/ItemStackRenderState;submit(Lcom/mojang/blaze3d/vertex/PoseStack;Lnet/minecraft/client/renderer/SubmitNodeCollector;III)V"))
	private void visualpvp$popEnd(CallbackInfo ci) {
		TotemTweaksModule.renderingPop = false;
	}
}
