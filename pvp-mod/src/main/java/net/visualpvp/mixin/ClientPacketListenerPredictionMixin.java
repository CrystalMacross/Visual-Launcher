package net.visualpvp.mixin;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.multiplayer.ClientPacketListener;
import net.minecraft.core.particles.ParticleOptions;
import net.minecraft.network.protocol.game.ClientboundExplodePacket;
import net.minecraft.network.protocol.game.ClientboundSoundPacket;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.sounds.SoundSource;
import net.visualpvp.prediction.AnchorPrediction;
import net.visualpvp.prediction.LocalExplosions;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Skips the server's copy of explosions and anchor charge sounds that were already played locally. */
@Mixin(ClientPacketListener.class)
public abstract class ClientPacketListenerPredictionMixin {
	@Unique private boolean visualpvp$echo;

	@Inject(method = "handleExplosion", at = @At(value = "INVOKE", shift = At.Shift.AFTER, target = "Lnet/minecraft/network/protocol/PacketUtils;ensureRunningOnSameThread(Lnet/minecraft/network/protocol/Packet;Lnet/minecraft/network/PacketListener;Lnet/minecraft/network/PacketProcessor;)V"))
	private void visualpvp$checkEcho(ClientboundExplodePacket packet, CallbackInfo ci) {
		visualpvp$echo = LocalExplosions.consumeEcho(packet.center());
	}

	@WrapOperation(method = "handleExplosion", at = @At(value = "INVOKE",
		target = "Lnet/minecraft/client/multiplayer/ClientLevel;playLocalSound(DDDLnet/minecraft/sounds/SoundEvent;Lnet/minecraft/sounds/SoundSource;FFZ)V"))
	private void visualpvp$skipEchoSound(ClientLevel level, double x, double y, double z, SoundEvent sound, SoundSource source,
		float volume, float pitch, boolean delay, Operation<Void> original) {
		if (!visualpvp$echo) original.call(level, x, y, z, sound, source, volume, pitch, delay);
	}

	@WrapOperation(method = "handleExplosion", at = @At(value = "INVOKE",
		target = "Lnet/minecraft/client/multiplayer/ClientLevel;addParticle(Lnet/minecraft/core/particles/ParticleOptions;DDDDDD)V"))
	private void visualpvp$skipEchoFlash(ClientLevel level, ParticleOptions particle, double x, double y, double z,
		double dx, double dy, double dz, Operation<Void> original) {
		if (!visualpvp$echo) original.call(level, particle, x, y, z, dx, dy, dz);
	}

	@Inject(method = "handleExplosion", at = @At("TAIL"))
	private void visualpvp$reset(ClientboundExplodePacket packet, CallbackInfo ci) {
		visualpvp$echo = false;
	}

	@Inject(method = "handleSoundEvent", cancellable = true, at = @At(value = "INVOKE", shift = At.Shift.AFTER, target = "Lnet/minecraft/network/protocol/PacketUtils;ensureRunningOnSameThread(Lnet/minecraft/network/protocol/Packet;Lnet/minecraft/network/PacketListener;Lnet/minecraft/network/PacketProcessor;)V"))
	private void visualpvp$dropChargeEcho(ClientboundSoundPacket packet, CallbackInfo ci) {
		if (packet.getSound().value() == SoundEvents.RESPAWN_ANCHOR_CHARGE
			&& AnchorPrediction.consumeChargeEcho(packet.getX(), packet.getY(), packet.getZ())) {
			ci.cancel();
		}
	}
}
