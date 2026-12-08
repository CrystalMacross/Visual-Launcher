package net.cpvpboost.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;

import net.cpvpboost.render.Culling;
import net.minecraft.client.particle.QuadParticleGroup;
import net.minecraft.client.renderer.culling.Frustum;

/** Skips particles that sit in a section the camera cannot see. */
@Mixin(QuadParticleGroup.class)
public abstract class QuadParticleGroupMixin {
	@WrapOperation(method = "extractRenderState", at = @At(value = "INVOKE", target = "Lnet/minecraft/client/renderer/culling/Frustum;pointInFrustum(DDD)Z"))
	private boolean cpvpboost$cullHiddenParticles(Frustum frustum, double x, double y, double z, Operation<Boolean> original) {
		return original.call(frustum, x, y, z) && !Culling.isPointHidden(x, y, z);
	}
}
