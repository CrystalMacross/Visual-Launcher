package net.cpvpessentials.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;
import com.llamalad7.mixinextras.sugar.Local;

import net.cpvpessentials.feature.ExplosionTweaks;
import net.minecraft.client.resources.sounds.SoundInstance;
import net.minecraft.client.sounds.SoundEngine;
import net.minecraft.sounds.SoundSource;

/** "No Explosion Sounds": every explosion sound ends up here, also delayed ones. */
@Mixin(SoundEngine.class)
public abstract class SoundEngineMixin {
	@Inject(method = "play", at = @At("HEAD"), cancellable = true)
	private void cpvpessentials$muteExplosions(SoundInstance sound, CallbackInfoReturnable<SoundEngine.PlayResult> cir) {
		if (ExplosionTweaks.explosionVolume() <= 0f && ExplosionTweaks.isExplosionSound(sound)) {
			cir.setReturnValue(SoundEngine.PlayResult.NOT_STARTED);
		}
	}

	@WrapOperation(
			method = "play",
			at = @At(value = "INVOKE", target = "Lnet/minecraft/client/sounds/SoundEngine;calculateVolume(FLnet/minecraft/sounds/SoundSource;)F"))
	private float cpvpessentials$softerExplosions(SoundEngine engine, float volume, SoundSource source, Operation<Float> original,
			@Local(argsOnly = true) SoundInstance sound) {
		float result = original.call(engine, volume, source);
		float factor = ExplosionTweaks.explosionVolume();
		if (factor < 1f && ExplosionTweaks.isExplosionSound(sound)) {
			result *= factor;
		}
		return result;
	}
}
