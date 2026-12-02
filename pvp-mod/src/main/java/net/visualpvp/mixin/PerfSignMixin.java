package net.visualpvp.mixin;

import com.llamalad7.mixinextras.injector.v2.WrapWithCondition;
import com.llamalad7.mixinextras.sugar.Local;
import com.mojang.blaze3d.vertex.PoseStack;
import net.minecraft.client.renderer.SubmitNodeCollector;
import net.minecraft.client.renderer.blockentity.AbstractSignRenderer;
import net.minecraft.client.renderer.blockentity.state.SignRenderState;
import net.minecraft.world.level.block.SignBlock;
import net.visualpvp.modules.utility.PerformanceModule;
import net.visualpvp.perf.SignCulling;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;

/** Performance: skip sign text nobody can read (facing away or too far to resolve). */
@Mixin(AbstractSignRenderer.class)
public abstract class PerfSignMixin {
	@Shadow protected abstract float getSignTextRenderScale();

	@WrapWithCondition(method = "submitSignWithText", at = @At(value = "INVOKE",
		target = "Lnet/minecraft/client/renderer/blockentity/AbstractSignRenderer;submitSignText(Lnet/minecraft/client/renderer/blockentity/state/SignRenderState;Lcom/mojang/blaze3d/vertex/PoseStack;Lnet/minecraft/client/renderer/SubmitNodeCollector;Z)V"))
	private boolean visualpvp$cullText(AbstractSignRenderer self, SignRenderState state, PoseStack pose, SubmitNodeCollector collector, boolean front,
		@Local(argsOnly = true) SignBlock block) {
		return !PerformanceModule.signCulling() || SignCulling.visible(state, block, getSignTextRenderScale(), front);
	}
}
