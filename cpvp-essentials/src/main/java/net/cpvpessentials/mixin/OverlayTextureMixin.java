package net.cpvpessentials.mixin;

import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import net.cpvpessentials.feature.DamageTint;
import net.minecraft.client.renderer.texture.DynamicTexture;
import net.minecraft.client.renderer.texture.OverlayTexture;

/** Damage Tint: gives access to the 16x16 texture that holds the red hurt flash of entities. */
@Mixin(OverlayTexture.class)
public abstract class OverlayTextureMixin {
	@Shadow
	@Final
	private DynamicTexture texture;

	@Inject(method = "<init>", at = @At("TAIL"))
	private void cpvpessentials$capture(CallbackInfo ci) {
		DamageTint.captureOverlay(this.texture);
	}
}
