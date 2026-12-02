package net.visualpvp.mixin;

import net.minecraft.core.BlockPos;
import net.minecraft.util.RandomSource;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.world.level.block.Block;
import net.visualpvp.modules.utility.PerformanceModule;
import net.visualpvp.perf.AmbientSpreader;
import org.jspecify.annotations.Nullable;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/**
 * Performance: vanilla does 2x667 random block lookups for ambient particles
 * (torch smoke, drips, spores...) in one go every tick, which shows up as a
 * spike on every 20th-of-a-second frame. The same picks are spread evenly over
 * the frames of that tick instead.
 */
@Mixin(ClientLevel.class)
public abstract class PerfClientLevelMixin implements AmbientSpreader {
	@Unique private static final int PICKS = 667;
	@Unique private static final long TICK_NANOS = 50_000_000L;

	@Shadow @Nullable private Block getMarkerParticleTarget() { throw new AssertionError(); }
	@Shadow public abstract void doAnimateTick(int x, int y, int z, int radius, RandomSource random, @Nullable Block marker, BlockPos.MutableBlockPos pos);

	@Unique private int visualpvp$pending, visualpvp$cx, visualpvp$cy, visualpvp$cz;
	@Unique private Block visualpvp$marker;
	@Unique private RandomSource visualpvp$random;
	@Unique private long visualpvp$last;
	@Unique private final BlockPos.MutableBlockPos visualpvp$pos = new BlockPos.MutableBlockPos();

	@Inject(method = "animateTick", at = @At("HEAD"), cancellable = true)
	private void visualpvp$queue(int x, int y, int z, CallbackInfo ci) {
		if (!PerformanceModule.ambientSpread()) {
			visualpvp$run(visualpvp$pending);
			return;
		}
		visualpvp$run(visualpvp$pending); // finish anything left over from the last tick
		visualpvp$cx = x; visualpvp$cy = y; visualpvp$cz = z;
		visualpvp$marker = getMarkerParticleTarget();
		visualpvp$random = RandomSource.create();
		visualpvp$pending = PICKS;
		visualpvp$last = System.nanoTime();
		ci.cancel();
	}

	@Override
	public void visualpvp$spreadAmbient() {
		if (visualpvp$pending <= 0) return;
		long now = System.nanoTime();
		long due = (PICKS * (now - visualpvp$last) + TICK_NANOS - 1) / TICK_NANOS;
		visualpvp$last = now;
		visualpvp$run((int) Math.min(visualpvp$pending, Math.max(1, due)));
	}

	@Unique
	private void visualpvp$run(int picks) {
		for (int i = 0; i < picks && visualpvp$pending > 0; i++, visualpvp$pending--) {
			doAnimateTick(visualpvp$cx, visualpvp$cy, visualpvp$cz, 16, visualpvp$random, visualpvp$marker, visualpvp$pos);
			doAnimateTick(visualpvp$cx, visualpvp$cy, visualpvp$cz, 32, visualpvp$random, visualpvp$marker, visualpvp$pos);
		}
	}
}
