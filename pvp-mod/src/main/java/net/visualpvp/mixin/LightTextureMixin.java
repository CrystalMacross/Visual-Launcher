package net.visualpvp.mixin;

import com.llamalad7.mixinextras.injector.ModifyExpressionValue;
import net.minecraft.client.renderer.LightTexture;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.visual.FullbrightModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;

@Mixin(LightTexture.class)
public abstract class LightTextureMixin {
	@ModifyExpressionValue(method = "updateLightTexture", at = @At(value = "INVOKE", target = "Ljava/lang/Double;floatValue()F", ordinal = 1))
	private float visualpvp$fullbright(float gamma) {
		FullbrightModule f = VisualPvP.get(FullbrightModule.class);
		return f.isEnabled() ? f.brightness.f() / 100f : gamma;
	}
}
