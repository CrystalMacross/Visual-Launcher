package net.visualpvp.mixin;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;
import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ClientLevel;
import net.visualpvp.modules.utility.PerformanceModule;
import net.visualpvp.perf.AmbientSpreader;
import net.visualpvp.perf.FrameLimiter;
import org.jspecify.annotations.Nullable;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Performance hooks in the frame loop. */
@Mixin(Minecraft.class)
public abstract class PerfMinecraftMixin {
	@Shadow @Nullable public ClientLevel level;

	@Inject(method = "runTick", at = @At("HEAD"))
	private void visualpvp$spreadAmbient(boolean tick, CallbackInfo ci) {
		if (level != null) ((AmbientSpreader) level).visualpvp$spreadAmbient();
	}

	/** The end-of-frame Thread.yield() only gives the CPU away; with enough cores nothing needs it. */
	@WrapOperation(method = "runTick", at = @At(value = "INVOKE", target = "Ljava/lang/Thread;yield()V"))
	private void visualpvp$skipYield(Operation<Void> original) {
		if (!PerformanceModule.skipYield()) original.call();
	}

	@WrapOperation(method = "runTick", at = @At(value = "INVOKE", target = "Lcom/mojang/blaze3d/systems/RenderSystem;limitDisplayFPS(I)V"))
	private void visualpvp$preciseLimiter(int fps, Operation<Void> original) {
		if (PerformanceModule.preciseLimiter()) FrameLimiter.limit(fps);
		else original.call(fps);
	}
}
