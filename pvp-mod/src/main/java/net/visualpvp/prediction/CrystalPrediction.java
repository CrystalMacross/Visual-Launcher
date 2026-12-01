package net.visualpvp.prediction;

import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.core.BlockPos;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.boss.enderdragon.EndCrystal;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.pvp.PredictionModule;
import org.jspecify.annotations.Nullable;

import java.util.Iterator;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/**
 * Crystal prediction.
 * <ul>
 *   <li>Removal: a crystal you hit is hidden and made unpickable right away ("pending"); if the
 *   server does not remove it within the resync window it is shown again.</li>
 *   <li>Placement: a placed crystal appears at once as a client-only entity (negative id) that is
 *   swapped for the server's crystal when it arrives, or dropped after a timeout.</li>
 * </ul>
 */
public final class CrystalPrediction {
	private record Pending(EndCrystal entity, long hitAtMs, long restoreAtMs) {}
	private record Predicted(EndCrystal entity, long createdMs, long deadlineMs) {}

	private static final Map<Integer, Pending> PENDING = new ConcurrentHashMap<>();
	private static final Map<Integer, Predicted> PREDICTED = new ConcurrentHashMap<>();
	private static @Nullable ClientLevel trackedLevel;
	private static boolean attackHeldAfterHit;
	private static int nextPredictedId = -1_000_000;

	private CrystalPrediction() {}

	static PredictionModule module() { return VisualPvP.get(PredictionModule.class); }

	// ------------------------------------------------------------------ removal

	public static void onPlayerAttack(Entity target) {
		PredictionModule m = module();
		if (!m.crystalsActive() || !m.crystalRemoval.on()) return;
		if (target instanceof EndCrystal crystal && crystal.level().isClientSide() && !crystal.isRemoved()) {
			long now = System.currentTimeMillis();
			PENDING.put(crystal.getId(), new Pending(crystal, now, now + timeoutMs()));
			attackHeldAfterHit = true;
			if (m.crystalExplosion.on()) {
				LocalExplosions.play((ClientLevel) crystal.level(), crystal.getX(), crystal.getY(), crystal.getZ(), timeoutMs() + 300);
			}
		}
	}

	/** A fresh attack press re-allows mining. */
	public static void onAttackPress() { attackHeldAfterHit = false; }

	/**
	 * Keeping the attack key held after breaking a crystal would start mining the obsidian below
	 * on the next tick (the crystal is gone on our screen). Block that until the key is released.
	 */
	public static boolean filterHeldAttack(boolean held) {
		if (!held) {
			attackHeldAfterHit = false;
			return false;
		}
		PredictionModule m = module();
		return !(attackHeldAfterHit && m.crystalsActive() && m.crystalRemoval.on());
	}

	public static boolean isPending(Entity entity) {
		if (PENDING.isEmpty()) return false;
		Pending p = PENDING.get(entity.getId());
		return p != null && p.entity() == entity;
	}

	public static boolean hasPending() { return !PENDING.isEmpty(); }

	// ------------------------------------------------------------------ placement

	public static boolean isPredicted(Entity entity) {
		if (PREDICTED.isEmpty() || entity.getId() >= 0) return false;
		Predicted p = PREDICTED.get(entity.getId());
		return p != null && p.entity() == entity;
	}

	public static void onClientPlace(ClientLevel level, BlockPos crystalPos) {
		PredictionModule m = module();
		if (!m.crystalsActive() || !m.crystalPlacement.on()) return;
		double x = crystalPos.getX() + 0.5, y = crystalPos.getY(), z = crystalPos.getZ() + 0.5;
		EndCrystal crystal = new EndCrystal(level, x, y, z);
		crystal.snapTo(x, y, z);
		crystal.setShowBottom(false);
		crystal.setId(nextPredictedId--);
		level.addEntity(crystal);
		long now = System.currentTimeMillis();
		PREDICTED.put(crystal.getId(), new Predicted(crystal, now, now + placementTimeoutMs()));
	}

	/** The server's crystal arrived: replace our placeholder, keeping its spin so nothing jumps. */
	public static void onServerCrystalAdded(ClientLevel level, EndCrystal real) {
		if (PREDICTED.isEmpty() || real.getId() < 0) return;
		Iterator<Predicted> it = PREDICTED.values().iterator();
		while (it.hasNext()) {
			Predicted p = it.next();
			if (p.entity().distanceToSqr(real) < 0.5625) {
				real.time = p.entity().time;
				level.removeEntity(p.entity().getId(), Entity.RemovalReason.DISCARDED);
				Ping.observe(System.currentTimeMillis() - p.createdMs());
				it.remove();
				return;
			}
		}
	}

	// ------------------------------------------------------------------ lifecycle

	public static void tick(Minecraft mc) {
		if (mc.level != trackedLevel) {
			trackedLevel = mc.level;
			PENDING.clear();
			PREDICTED.clear();
			LocalExplosions.clear();
		}
		LocalExplosions.prune();
		PredictionModule m = module();
		long now = System.currentTimeMillis();

		if (m.crystalsActive() && m.crystalPlacement.on()) {
			Iterator<Predicted> it = PREDICTED.values().iterator();
			while (it.hasNext()) {
				Predicted p = it.next();
				if (now >= p.deadlineMs()) {
					if (mc.level != null) mc.level.removeEntity(p.entity().getId(), Entity.RemovalReason.DISCARDED);
					it.remove();
				}
			}
		} else {
			removeAllPredicted(mc.level);
		}

		if (m.crystalsActive() && m.crystalRemoval.on()) {
			Iterator<Pending> it = PENDING.values().iterator();
			while (it.hasNext()) {
				Pending p = it.next();
				if (p.entity().isRemoved()) {
					Ping.observe(now - p.hitAtMs());
					it.remove();
				} else if (now >= p.restoreAtMs()) {
					it.remove(); // the server kept it: show it again
				}
			}
		} else {
			PENDING.clear();
		}
	}

	public static void clearAll() {
		removeAllPredicted(Minecraft.getInstance().level);
		PENDING.clear();
	}

	private static void removeAllPredicted(@Nullable ClientLevel level) {
		if (level != null) {
			for (Predicted p : PREDICTED.values()) level.removeEntity(p.entity().getId(), Entity.RemovalReason.DISCARDED);
		}
		PREDICTED.clear();
	}

	// ------------------------------------------------------------------ timing

	static long timeoutMs() {
		String mode = module().resync.get();
		if (PredictionModule.FAST.equals(mode)) return 300;
		if (PredictionModule.PATIENT.equals(mode)) return 1000;
		long fromPing = 2L * Ping.pingMs() + 150;
		long fromMeasured = Ping.observedRoundTripMs < 0 ? 0 : (long) (Ping.observedRoundTripMs * 1.5) + 150;
		return Math.max(250, Math.min(2500, Math.max(fromPing, fromMeasured)));
	}

	private static long placementTimeoutMs() {
		long fromPing = 2L * Ping.pingMs() + 250;
		long fromMeasured = Ping.observedRoundTripMs < 0 ? 0 : (long) (Ping.observedRoundTripMs * 1.6) + 250;
		return Math.max(timeoutMs(), Math.max(500, Math.min(3000, Math.max(fromPing, fromMeasured))));
	}
}
