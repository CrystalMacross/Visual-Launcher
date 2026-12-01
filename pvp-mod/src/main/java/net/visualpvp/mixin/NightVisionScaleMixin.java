package net.visualpvp.mixin;

import net.minecraft.client.Minecraft;
import net.minecraft.client.renderer.GameRenderer;
import net.minecraft.world.effect.MobEffects;
import net.minecraft.world.entity.LivingEntity;
import net.visualpvp.modules.visual.NightVisionModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/** Full night vision strength for the module (vanilla would read the missing effect). */
@Mixin(GameRenderer.class)
public abstract class NightVisionScaleMixin {
	@Inject(method = "getNightVisionScale", at = @At("HEAD"), cancellable = true)
	private static void visualpvp$fullScale(LivingEntity entity, float delta, CallbackInfoReturnable<Float> cir) {
		if (NightVisionModule.active() && entity == Minecraft.getInstance().player && !entity.hasEffect(MobEffects.NIGHT_VISION)) {
			cir.setReturnValue(1f);
		}
	}
}
