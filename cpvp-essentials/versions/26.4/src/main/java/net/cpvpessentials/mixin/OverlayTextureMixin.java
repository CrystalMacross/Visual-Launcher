package net.cpvpessentials.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

import com.mojang.renderpearl.api.textures.GpuTextureView;

import net.cpvpessentials.feature.DamageTint;
import net.minecraft.client.renderer.texture.OverlayTexture;

/** Damage Tint (26.4): entities are drawn with the custom hit colour texture while Damage Tint is on. */
@Mixin(OverlayTexture.class)
public abstract class OverlayTextureMixin {
	@Inject(method = "getTextureView", at = @At("RETURN"), cancellable = true)
	private void cpvpessentials$tint(CallbackInfoReturnable<GpuTextureView> cir) {
		GpuTextureView tinted = DamageTint.overlay(cir.getReturnValue());
		if (tinted != cir.getReturnValue()) {
			cir.setReturnValue(tinted);
		}
	}
}
