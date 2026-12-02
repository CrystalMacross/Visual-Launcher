package net.visualpvp.mixin;

import net.minecraft.client.renderer.special.ShieldSpecialRenderer;
import net.visualpvp.modules.pvp.ShieldTweaksModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.ModifyArg;

/** Shield status colours: tints the shield model of whoever is holding it. */
@Mixin(ShieldSpecialRenderer.class)
public abstract class ShieldRendererMixin {
	@ModifyArg(method = "submit", index = 8, at = @At(value = "INVOKE",
		target = "Lnet/minecraft/client/renderer/SubmitNodeCollector;submitModelPart(Lnet/minecraft/client/model/geom/ModelPart;Lcom/mojang/blaze3d/vertex/PoseStack;Lnet/minecraft/client/renderer/rendertype/RenderType;IILnet/minecraft/client/renderer/texture/TextureAtlasSprite;ZZILnet/minecraft/client/renderer/feature/ModelFeatureRenderer$CrumblingOverlay;I)V"))
	private int visualpvp$tint(int color) {
		return ShieldTweaksModule.tint(color);
	}
}
