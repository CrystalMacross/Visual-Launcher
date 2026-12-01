package net.visualpvp.prediction;

import it.unimi.dsi.fastutil.longs.LongOpenHashSet;
import it.unimi.dsi.fastutil.longs.LongSet;
import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.core.BlockPos;
import net.minecraft.core.SectionPos;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.sounds.SoundSource;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockState;
import net.visualpvp.mixin.ClientLevelPredictionAccessor;
import net.visualpvp.modules.pvp.PredictionModule;
import org.jspecify.annotations.Nullable;

import java.util.*;
import java.util.concurrent.ConcurrentHashMap;

/**
 * Anchor prediction.
 * <ul>
 *   <li>Charge sound plays at once (vanilla already predicts the charge level), the server's
 *   duplicate is dropped.</li>
 *   <li>Detonation: the anchor is hidden right away. "Invisible" only hides the visuals (collision
 *   and aiming stay vanilla until the server confirms); "Client-side air" turns it into air through
 *   vanilla's block prediction. Unconfirmed predictions are reverted after the resync window.</li>
 * </ul>
 */
public final class AnchorPrediction {
	private record AirPrediction(int sequence, long deadlineMs) {}
	private record ExpectedSound(double x, double y, double z, long expiresMs) {}

	private static final Set<Long> HIDDEN = ConcurrentHashMap.newKeySet();
	private static final Map<Long, Long> HIDDEN_UNTIL = new HashMap<>();
	private static final Map<Long, Long> HIDDEN_AT = new HashMap<>();
	private static final Map<Long, AirPrediction> AIR = new HashMap<>();
	private static final List<ExpectedSound> EXPECTED_SOUNDS = new ArrayList<>();
	private static final LongSet URGENT_SECTIONS = new LongOpenHashSet();
	private static @Nullable ClientLevel trackedLevel;

	private AnchorPrediction() {}

	private static PredictionModule module() { return CrystalPrediction.module(); }

	public static boolean isHidden(long pos) { return !HIDDEN.isEmpty() && HIDDEN.contains(pos); }
	public static boolean isHidden(BlockPos pos) { return isHidden(pos.asLong()); }

	// ------------------------------------------------------------------ charging

	public static void onClientCharge(Level level, BlockPos pos) {
		PredictionModule m = module();
		if (!m.anchorsActive() || !m.anchorChargeSound.on()) return;
		level.playLocalSound(pos, SoundEvents.RESPAWN_ANCHOR_CHARGE, SoundSource.BLOCKS, 1.0F, 1.0F, false);
		EXPECTED_SOUNDS.add(new ExpectedSound(pos.getX() + 0.5, pos.getY() + 0.5, pos.getZ() + 0.5, System.currentTimeMillis() + 3000));
	}

	/** True when this server charge sound was already played locally. */
	public static boolean consumeChargeEcho(double x, double y, double z) {
		long now = System.currentTimeMillis();
		EXPECTED_SOUNDS.removeIf(s -> s.expiresMs() < now);
		Iterator<ExpectedSound> it = EXPECTED_SOUNDS.iterator();
		while (it.hasNext()) {
			ExpectedSound s = it.next();
			if (Math.abs(s.x() - x) < 0.6 && Math.abs(s.y() - y) < 0.6 && Math.abs(s.z() - z) < 0.6) {
				it.remove();
				return true;
			}
		}
		return false;
	}

	// ------------------------------------------------------------------ detonation

	/** Charged anchors explode everywhere but the Nether. */
	public static boolean willExplode(Level level) { return level.dimension() != Level.NETHER; }

	public static void onClientDetonate(Level level, BlockPos pos) {
		PredictionModule m = module();
		if (!m.anchorsActive() || !m.anchorRemoval.on() || !willExplode(level)) return;
		long key = pos.asLong();
		long deadline = System.currentTimeMillis() + timeoutMs();
		if (PredictionModule.CLIENT_AIR.equals(m.anchorPlaceholder.get())) {
			if (!(level instanceof ClientLevel client)) return;
			int sequence = ((ClientLevelPredictionAccessor) client).visualpvp$predictionHandler().currentSequence();
			AIR.put(key, new AirPrediction(sequence, deadline));
			level.setBlock(pos, Blocks.AIR.defaultBlockState(), 11);
			redrawNextFrame(pos);
		} else {
			HIDDEN.add(key);
			HIDDEN_UNTIL.put(key, deadline);
			HIDDEN_AT.put(key, System.currentTimeMillis());
			markDirty(pos);
			redrawNextFrame(pos);
		}
		if (level instanceof ClientLevel client) {
			LocalExplosions.play(client, pos.getX() + 0.5, pos.getY() + 0.5, pos.getZ() + 0.5, timeoutMs() + 300);
		}
	}

	/** The server sent the real block: once the anchor is gone, stop hiding it. */
	public static void onServerBlockUpdate(BlockPos pos, BlockState serverState) {
		if (serverState.is(Blocks.RESPAWN_ANCHOR)) return;
		long key = pos.asLong();
		if (HIDDEN.remove(key)) {
			HIDDEN_UNTIL.remove(key);
			Long at = HIDDEN_AT.remove(key);
			if (at != null) Ping.observe(System.currentTimeMillis() - at);
			markDirty(pos);
		}
	}

	// ------------------------------------------------------------------ chunk rebuilds

	/** Rebuild the sections around the anchor synchronously next frame so it vanishes without delay. */
	private static void redrawNextFrame(BlockPos pos) {
		for (int dx = -1; dx <= 1; dx += 2)
			for (int dy = -1; dy <= 1; dy += 2)
				for (int dz = -1; dz <= 1; dz += 2)
					URGENT_SECTIONS.add(SectionPos.asLong(pos.offset(dx, dy, dz)));
	}

	public static long[] takeUrgentSections() {
		if (URGENT_SECTIONS.isEmpty()) return new long[0];
		long[] sections = URGENT_SECTIONS.toLongArray();
		URGENT_SECTIONS.clear();
		return sections;
	}

	private static void markDirty(BlockPos pos) {
		Minecraft mc = Minecraft.getInstance();
		if (mc.levelRenderer != null && mc.level != null) {
			BlockState state = mc.level.getBlockState(pos);
			mc.levelRenderer.blockChanged(mc.level, pos, state, state, 11);
		}
	}

	// ------------------------------------------------------------------ lifecycle

	public static void tick(Minecraft mc) {
		if (mc.level != trackedLevel) {
			trackedLevel = mc.level;
			HIDDEN.clear();
			HIDDEN_UNTIL.clear();
			HIDDEN_AT.clear();
			AIR.clear();
			EXPECTED_SOUNDS.clear();
			URGENT_SECTIONS.clear();
			return;
		}
		PredictionModule m = module();
		if ((!m.anchorsActive() || !m.anchorRemoval.on()) && !HIDDEN.isEmpty()) {
			for (Long key : HIDDEN) markDirty(BlockPos.of(key));
			HIDDEN.clear();
			HIDDEN_UNTIL.clear();
		}
		long now = System.currentTimeMillis();
		Iterator<Map.Entry<Long, Long>> hidden = HIDDEN_UNTIL.entrySet().iterator();
		while (hidden.hasNext()) {
			Map.Entry<Long, Long> e = hidden.next();
			if (now >= e.getValue()) {
				HIDDEN.remove(e.getKey());
				HIDDEN_AT.remove(e.getKey());
				markDirty(BlockPos.of(e.getKey()));
				hidden.remove();
			}
		}
		Iterator<Map.Entry<Long, AirPrediction>> air = AIR.entrySet().iterator();
		while (air.hasNext()) {
			Map.Entry<Long, AirPrediction> e = air.next();
			if (now >= e.getValue().deadlineMs()) {
				air.remove();
				if (mc.level != null) {
					// give the block back to the server's state if it never confirmed
					((ClientLevelPredictionAccessor) mc.level).visualpvp$predictionHandler().endPredictionsUpTo(e.getValue().sequence(), mc.level);
				}
			}
		}
	}

	public static void clearAll() {
		for (Long key : HIDDEN) if (Minecraft.getInstance().level != null) markDirty(BlockPos.of(key));
		HIDDEN.clear();
		HIDDEN_UNTIL.clear();
		HIDDEN_AT.clear();
		AIR.clear();
		EXPECTED_SOUNDS.clear();
	}

	private static long timeoutMs() {
		double measured = Ping.observedRoundTripMs;
		long fromMeasured = measured < 0 ? 0 : (long) (measured * 1.5) + 400;
		return Math.max(600, Math.min(3000, Math.max(2L * Ping.pingMs() + 400, fromMeasured)));
	}
}
