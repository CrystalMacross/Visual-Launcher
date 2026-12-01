package net.visualpvp.mixin;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;
import com.mojang.blaze3d.vertex.PoseStack;
import net.minecraft.client.renderer.SubmitNodeCollector;
import net.minecraft.client.renderer.Sheets;
import net.minecraft.client.renderer.block.model.BakedQuad;
import net.minecraft.client.renderer.item.ItemStackRenderState;
import net.minecraft.client.renderer.rendertype.RenderType;
import net.minecraft.world.item.ItemDisplayContext;
import net.minecraft.util.ARGB;
import net.visualpvp.modules.visual.TotemTweaksModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;

import java.util.List;

/** Totem pop transparency: translucent render type with the alpha carried by the tint. */
@Mixin(targets = "net.minecraft.client.renderer.item.ItemStackRenderState$LayerRenderState")
public abstract class ItemLayerRenderStateMixin {
	@WrapOperation(method = "submit", at = @At(value = "INVOKE",
		target = "Lnet/minecraft/client/renderer/SubmitNodeCollector;submitItem(Lcom/mojang/blaze3d/vertex/PoseStack;Lnet/minecraft/world/item/ItemDisplayContext;III[ILjava/util/List;Lnet/minecraft/client/renderer/rendertype/RenderType;Lnet/minecraft/client/renderer/item/ItemStackRenderState$FoilType;)V"))
	private void visualpvp$translucentPop(SubmitNodeCollector collector, PoseStack pose, ItemDisplayContext context, int light,
		int overlay, int outline, int[] tints, List<BakedQuad> quads, RenderType type, ItemStackRenderState.FoilType foil, Operation<Void> original) {
		if (!TotemTweaksModule.renderingPop) {
			original.call(collector, pose, context, light, overlay, outline, tints, quads, type, foil);
			return;
		}
		int alpha = Math.round(TotemTweaksModule.get().opacity() * 255);
		int[] tint = {ARGB.color(alpha, 255, 255, 255)};
		original.call(collector, pose, context, light, overlay, outline, tint, TotemTweaksModule.tinted(quads), Sheets.translucentItemSheet(), foil);
	}
}
