package net.cpvpboost.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;

import net.cpvpboost.render.BoostStats;
import net.cpvpboost.render.FastDraw;

/**
 * Inside the fast chunk draw loop every draw asks for the same vertex array object again. Binding the object that
 * is already bound is a wasted driver call, so it is skipped there (and only there).
 */
@Mixin(targets = { "com.mojang.blaze3d.opengl.VertexArrayCache$Separate", "com.mojang.blaze3d.opengl.VertexArrayCache$Emulated" })
public abstract class VertexArrayCacheMixin {
	@WrapOperation(method = "bindVertexArray", at = @At(value = "INVOKE", target = "Lcom/mojang/blaze3d/opengl/GlStateManager;_glBindVertexArray(I)V"))
	private void cpvpboost$skipSameVertexArray(int vertexArray, Operation<Void> original) {
		if (FastDraw.active) {
			if (FastDraw.boundVertexArray == vertexArray) {
				BoostStats.skippedBinds++;
				return;
			}
			FastDraw.boundVertexArray = vertexArray;
		}
		original.call(vertexArray);
	}
}
