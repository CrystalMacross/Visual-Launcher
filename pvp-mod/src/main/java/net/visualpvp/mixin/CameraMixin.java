package net.visualpvp.mixin;

import net.minecraft.client.Camera;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.visual.FreelookModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.ModifyArgs;
import org.spongepowered.asm.mixin.injection.invoke.arg.Args;

@Mixin(Camera.class)
public abstract class CameraMixin {
	@ModifyArgs(method = "setup", at = @At(value = "INVOKE", target = "Lnet/minecraft/client/Camera;setRotation(FF)V", ordinal = 0))
	private void visualpvp$freelookRiding(Args args) {
		visualpvp$freelook(args);
	}

	@ModifyArgs(method = "setup", at = @At(value = "INVOKE", target = "Lnet/minecraft/client/Camera;setRotation(FF)V", ordinal = 1))
	private void visualpvp$freelook(Args args) {
		FreelookModule f = VisualPvP.get(FreelookModule.class);
		if (f.isActive()) {
			args.set(0, f.cameraYaw());
			args.set(1, f.cameraPitch());
		}
	}
}
