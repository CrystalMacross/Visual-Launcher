package net.visualpvp.mixin;

import com.llamalad7.mixinextras.injector.ModifyExpressionValue;
import net.minecraft.client.renderer.LightTexture;
import net.visualpvp.modules.visual.NightVisionModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;

/** Night Vision module: the lightmap behaves as if the local player had the effect. */
@Mixin(LightTexture.class)
public abstract class NightVisionLightMixin {
	@ModifyExpressionValue(method = "updateLightTexture", at = @At(value = "INVOKE",
		target = "Lnet/minecraft/client/player/LocalPlayer;hasEffect(Lnet/minecraft/core/Holder;)Z", ordinal = 0))
	private boolean visualpvp$nightVision(boolean original) {
		return original || NightVisionModule.active();
	}
}
