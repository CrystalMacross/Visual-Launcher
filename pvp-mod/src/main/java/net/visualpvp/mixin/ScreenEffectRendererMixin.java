package net.visualpvp.mixin;

import net.minecraft.client.renderer.ScreenEffectRenderer;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.pvp.LowFireModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.ModifyArg;

@Mixin(ScreenEffectRenderer.class)
public abstract class ScreenEffectRendererMixin {
	@ModifyArg(method = "renderFire", at = @At(value = "INVOKE", target = "Lcom/mojang/blaze3d/vertex/PoseStack;translate(FFF)V"), index = 1)
	private static float visualpvp$lowFire(float y) {
		LowFireModule m = VisualPvP.get(LowFireModule.class);
		return m.isEnabled() ? y - m.height.f() : y;
	}
}
