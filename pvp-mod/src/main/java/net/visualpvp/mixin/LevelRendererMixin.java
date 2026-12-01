package net.visualpvp.mixin;

import net.minecraft.client.renderer.LevelRenderer;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.pvp.BlockOutlineModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.ModifyArgs;
import org.spongepowered.asm.mixin.injection.invoke.arg.Args;

@Mixin(LevelRenderer.class)
public abstract class LevelRendererMixin {
	@ModifyArgs(method = "renderBlockOutline", at = @At(value = "INVOKE",
		target = "Lnet/minecraft/client/renderer/LevelRenderer;renderHitOutline(Lcom/mojang/blaze3d/vertex/PoseStack;Lcom/mojang/blaze3d/vertex/VertexConsumer;DDDLnet/minecraft/client/renderer/state/BlockOutlineRenderState;IF)V",
		ordinal = 1))
	private void visualpvp$outline(Args args) {
		BlockOutlineModule m = VisualPvP.get(BlockOutlineModule.class);
		if (!m.isEnabled()) return;
		args.set(6, m.color.color());
		args.set(7, m.thickness.f());
	}
}
