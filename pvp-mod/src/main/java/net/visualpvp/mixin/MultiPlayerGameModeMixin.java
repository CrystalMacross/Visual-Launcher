package net.visualpvp.mixin;

import net.minecraft.client.multiplayer.MultiPlayerGameMode;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.player.Player;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.pvp.PredictionModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(MultiPlayerGameMode.class)
public abstract class MultiPlayerGameModeMixin {
	/** After the attack packet is sent, predict the crystal breaking. */
	@Inject(method = "attack", at = @At("TAIL"))
	private void visualpvp$predictCrystal(Player player, Entity target, CallbackInfo ci) {
		VisualPvP.get(PredictionModule.class).onAttack(target);
	}
}
