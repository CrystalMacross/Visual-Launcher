package net.visualpvp.prediction;

import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.phys.Vec3;

import java.util.ArrayList;
import java.util.Iterator;
import java.util.List;

/**
 * Plays an explosion's sound and flash locally at once and remembers it, so the server's copy of
 * the same explosion (its "echo") can be skipped instead of playing twice.
 */
public final class LocalExplosions {
	private record ExpectedBoom(double x, double y, double z, long deadlineMs) {}

	private static final long MIN_WINDOW_MS = 2500;
	private static final List<ExpectedBoom> EXPECTED = new ArrayList<>();

	private LocalExplosions() {}

	public static void play(ClientLevel level, double x, double y, double z, long windowMs) {
		float pitch = (1.0F + (level.random.nextFloat() - level.random.nextFloat()) * 0.2F) * 0.7F;
		level.playLocalSound(x, y, z, SoundEvents.GENERIC_EXPLODE.value(), SoundSource.BLOCKS, 4.0F, pitch, false);
		level.addParticle(ParticleTypes.EXPLOSION_EMITTER, x, y, z, 1.0, 0.0, 0.0);
		EXPECTED.add(new ExpectedBoom(x, y, z, System.currentTimeMillis() + Math.max(MIN_WINDOW_MS, windowMs)));
	}

	/** True when the server explosion at {@code center} was already shown locally. */
	public static boolean consumeEcho(Vec3 center) {
		if (EXPECTED.isEmpty()) return false;
		long now = System.currentTimeMillis();
		Iterator<ExpectedBoom> it = EXPECTED.iterator();
		while (it.hasNext()) {
			ExpectedBoom b = it.next();
			if (now > b.deadlineMs()) {
				it.remove();
			} else if (center.distanceToSqr(b.x(), b.y(), b.z()) < 1.0) {
				it.remove();
				return true;
			}
		}
		return false;
	}

	static void prune() {
		if (EXPECTED.isEmpty()) return;
		long now = System.currentTimeMillis();
		EXPECTED.removeIf(b -> now > b.deadlineMs());
	}

	static void clear() { EXPECTED.clear(); }
}
