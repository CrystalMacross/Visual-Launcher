package net.visualpvp.mixin;

import net.minecraft.client.Camera;
import net.minecraft.client.renderer.GameRenderer;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.pvp.NoHurtCamModule;
import net.visualpvp.modules.visual.ZoomModule;
import org.joml.Matrix4f;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.ModifyArg;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(GameRenderer.class)
public abstract class GameRendererMixin {
	@Inject(method = "getFov", at = @At("RETURN"), cancellable = true)
	private void visualpvp$zoom(Camera camera, float tickDelta, boolean changingFov, CallbackInfoReturnable<Float> cir) {
		ZoomModule zoom = VisualPvP.get(ZoomModule.class);
		if (!zoom.isEnabled()) return;
		float d = zoom.divisor();
		if (d > 1.0001f) cir.setReturnValue(cir.getReturnValueF() / d);
	}

	@ModifyArg(method = "bobHurt", at = @At(value = "INVOKE", target = "Lcom/mojang/math/Axis;rotationDegrees(F)Lorg/joml/Quaternionf;", ordinal = 2))
	private float visualpvp$hurtCam(float degrees) {
		NoHurtCamModule m = VisualPvP.get(NoHurtCamModule.class);
		return m.isEnabled() ? degrees * m.strength.f() / 100f : degrees;
	}

	@Inject(method = "renderItemInHand", at = @At("HEAD"), cancellable = true)
	private void visualpvp$hideHand(float tickDelta, boolean sleeping, Matrix4f matrix, CallbackInfo ci) {
		if (VisualPvP.get(ZoomModule.class).hideHand()) ci.cancel();
	}
}
