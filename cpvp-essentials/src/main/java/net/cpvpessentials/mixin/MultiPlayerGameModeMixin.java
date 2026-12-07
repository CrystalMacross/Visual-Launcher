package net.cpvpessentials.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import net.cpvpessentials.feature.CrystalOptimizer;
import net.minecraft.client.multiplayer.MultiPlayerGameMode;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.player.Player;

/** Crystal Optimizer: hooks the moment the local player attacks an entity. */
@Mixin(MultiPlayerGameMode.class)
public abstract class MultiPlayerGameModeMixin {
	@Inject(method = "attack", at = @At("HEAD"))
	private void cpvpessentials$beforeAttack(Player player, Entity target, CallbackInfo ci) {
		CrystalOptimizer.beforeAttack(player, target);
	}

	@Inject(method = "attack", at = @At("TAIL"))
	private void cpvpessentials$afterAttack(Player player, Entity target, CallbackInfo ci) {
		CrystalOptimizer.afterAttack(target);
	}
}
