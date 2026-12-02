package net.visualpvp.mixin;

import net.minecraft.client.Camera;
import net.minecraft.client.sounds.SoundEngine;
import net.minecraft.world.phys.Vec3;
import net.visualpvp.modules.utility.PerformanceModule;
import org.joml.Vector3fc;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/**
 * Performance: the audio listener is pushed to the sound thread every frame,
 * even when the camera has not moved. Unchanged positions are re-sent only
 * occasionally, and at very high FPS at most every few milliseconds.
 */
@Mixin(SoundEngine.class)
public abstract class PerfSoundMixin {
	@Shadow private boolean loaded;

	@Unique private static final long MIN_GAP = 4_000_000L;      // 4 ms
	@Unique private static final long REFRESH = 250_000_000L;    // 250 ms
	@Unique private final double[] visualpvp$sent = new double[9];
	@Unique private long visualpvp$at = Long.MIN_VALUE / 2;

	@Inject(method = "updateSource", at = @At("HEAD"), cancellable = true)
	private void visualpvp$dedupe(Camera camera, CallbackInfo ci) {
		if (!PerformanceModule.leanAudio() || !loaded || !camera.isInitialized()) return;
		Vec3 p = camera.position();
		Vector3fc f = camera.forwardVector(), u = camera.upVector();
		double[] s = visualpvp$sent;
		boolean same = s[0] == p.x && s[1] == p.y && s[2] == p.z && s[3] == f.x() && s[4] == f.y() && s[5] == f.z()
			&& s[6] == u.x() && s[7] == u.y() && s[8] == u.z();
		long now = System.nanoTime(), since = now - visualpvp$at;
		if (since < (same ? REFRESH : MIN_GAP)) { ci.cancel(); return; }
		s[0] = p.x; s[1] = p.y; s[2] = p.z; s[3] = f.x(); s[4] = f.y(); s[5] = f.z(); s[6] = u.x(); s[7] = u.y(); s[8] = u.z();
		visualpvp$at = now;
	}
}
