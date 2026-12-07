package net.cpvpessentials.feature;

import net.cpvpessentials.config.CpvpConfig;
import net.minecraft.client.resources.sounds.SoundInstance;
import net.minecraft.core.particles.ParticleOptions;
import net.minecraft.core.particles.ParticleType;
import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.resources.Identifier;
import net.minecraft.sounds.SoundEvents;

/** "No Explosion Sounds" and "No Explosion Particles". */
public final class ExplosionTweaks {
	private static Identifier explodeSound;

	private ExplosionTweaks() {
	}

	private static Identifier explodeSound() {
		if (explodeSound == null) {
			explodeSound = SoundEvents.GENERIC_EXPLODE.value().location();
		}
		return explodeSound;
	}

	/** True for the boom of end crystals, respawn anchors, beds, TNT and creepers. */
	public static boolean isExplosionSound(SoundInstance sound) {
		return sound != null && explodeSound().equals(sound.getIdentifier());
	}

	/** Volume multiplier for explosion sounds: 1 = untouched, 0 = silent. */
	public static float explosionVolume() {
		CpvpConfig config = CpvpConfig.get();
		return config.noExplosionSounds ? config.explosionVolume / 100f : 1f;
	}

	private static boolean isExplosionType(ParticleType<?> type) {
		return type == ParticleTypes.EXPLOSION || type == ParticleTypes.EXPLOSION_EMITTER;
	}

	/** The big explosion clouds (also when they come from somewhere else than an explosion packet). */
	public static boolean hideParticle(ParticleOptions options) {
		return CpvpConfig.get().noExplosionParticles && options != null && isExplosionType(options.getType());
	}

	/**
	 * The smoke and poof particles a real explosion spreads over its radius. Wind charges use their own
	 * gust particles and are never touched.
	 */
	public static boolean hideDebris(ParticleOptions explosionParticle) {
		CpvpConfig config = CpvpConfig.get();
		return config.noExplosionParticles && config.hideExplosionDebris && explosionParticle != null
				&& isExplosionType(explosionParticle.getType());
	}
}
