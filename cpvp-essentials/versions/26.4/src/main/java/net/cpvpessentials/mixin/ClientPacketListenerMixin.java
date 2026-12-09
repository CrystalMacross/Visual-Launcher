package net.cpvpessentials.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import com.llamalad7.mixinextras.injector.v2.WrapWithCondition;
import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;
import com.llamalad7.mixinextras.sugar.Local;

import net.cpvpessentials.feature.CrystalOptimizer;
import net.cpvpessentials.feature.ExplosionTweaks;
import net.cpvpessentials.feature.TotemTweaks;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.multiplayer.ClientPacketListener;
import net.minecraft.client.particle.ParticleEngine;
import net.minecraft.core.particles.ExplosionParticleInfo;
import net.minecraft.core.particles.ParticleOptions;
import net.minecraft.network.protocol.game.ClientboundEntityEventPacket;
import net.minecraft.network.protocol.game.ClientboundExplodePacket;
import net.minecraft.network.protocol.game.ClientboundRemoveEntitiesPacket;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.sounds.SoundSource;
import net.minecraft.util.random.WeightedList;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.phys.Vec3;

@Mixin(ClientPacketListener.class)
public abstract class ClientPacketListenerMixin {
	@Shadow
	private ClientLevel level;

	// ---- No Explosion Particles: smoke / poof spread over the blast radius --------------------------

	@WrapWithCondition(
			method = "handleExplosion",
			at = @At(value = "INVOKE", target = "Lnet/minecraft/client/multiplayer/ClientLevel;trackExplosionEffects(Lnet/minecraft/world/phys/Vec3;FILnet/minecraft/util/random/WeightedList;)V"))
	private boolean cpvpessentials$explosionDebris(ClientLevel clientLevel, Vec3 center, float radius, int blockCount,
			WeightedList<ExplosionParticleInfo> blockParticles, @Local(argsOnly = true) ClientboundExplodePacket packet) {
		return !ExplosionTweaks.hideDebris(packet.explosionParticle().orElse(null));
	}

	// ---- Totem Tweaks ---------------------------------------------------------------------------------

	@WrapOperation(
			method = "handleEntityEvent",
			at = @At(value = "INVOKE", target = "Lnet/minecraft/client/particle/ParticleEngine;createTrackingEmitter(Lnet/minecraft/world/entity/Entity;Lnet/minecraft/core/particles/ParticleOptions;I)V"))
	private void cpvpessentials$totemParticles(ParticleEngine engine, Entity entity, ParticleOptions particle, int lifetime,
			Operation<Void> original) {
		int ticks = TotemTweaks.particleLifetime(lifetime);
		if (ticks > 0) {
			original.call(engine, entity, particle, ticks);
		}
	}

	@WrapWithCondition(
			method = "handleEntityEvent",
			at = @At(value = "INVOKE", target = "Lnet/minecraft/client/multiplayer/ClientLevel;playLocalSound(DDDLnet/minecraft/sounds/SoundEvent;Lnet/minecraft/sounds/SoundSource;FFZ)V"))
	private boolean cpvpessentials$totemSound(ClientLevel clientLevel, double x, double y, double z, SoundEvent sound,
			SoundSource source, float volume, float pitch, boolean distanceDelay) {
		return TotemTweaks.playSound();
	}

	@Inject(method = "handleEntityEvent", at = @At("TAIL"))
	private void cpvpessentials$countPops(ClientboundEntityEventPacket packet, CallbackInfo ci) {
		if (this.level == null) {
			return;
		}
		byte event = packet.getEventId();
		if (event == TotemTweaks.EVENT_TOTEM || event == TotemTweaks.EVENT_DEATH) {
			Entity entity = packet.getEntity(this.level);
			if (entity != null) {
				TotemTweaks.onEntityEvent(entity, event);
			}
		}
	}

	// ---- Crystal Optimizer ------------------------------------------------------------------------------

	/** The server confirmed that these entities are gone (only reached on the main thread). */
	@Inject(method = "handleRemoveEntities", at = @At("TAIL"))
	private void cpvpessentials$entitiesRemoved(ClientboundRemoveEntitiesPacket packet, CallbackInfo ci) {
		CrystalOptimizer.onEntitiesRemoved(packet.entityIds());
	}
}
