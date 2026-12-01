package net.visualpvp.mixin;

import net.minecraft.client.Minecraft;
import net.minecraft.client.MouseHandler;
import net.minecraft.client.input.MouseButtonInfo;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.visual.ZoomModule;
import net.visualpvp.util.CpsTracker;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.ModifyArgs;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.invoke.arg.Args;

@Mixin(MouseHandler.class)
public abstract class MouseHandlerMixin {
	@Shadow @Final private Minecraft minecraft;

	@Inject(method = "onButton", at = @At("HEAD"))
	private void visualpvp$cps(long window, MouseButtonInfo info, int action, CallbackInfo ci) {
		if (action == 1 && minecraft.screen == null && minecraft.player != null && window == minecraft.getWindow().handle()) {
			CpsTracker.click(info.button());
		}
	}

	@Inject(method = "onScroll", at = @At("HEAD"), cancellable = true)
	private void visualpvp$zoomScroll(long window, double h, double v, CallbackInfo ci) {
		if (minecraft.screen == null && VisualPvP.get(ZoomModule.class).onScroll(v)) ci.cancel();
	}

	@ModifyArgs(method = "turnPlayer", at = @At(value = "INVOKE", target = "Lnet/minecraft/client/player/LocalPlayer;turn(DD)V"))
	private void visualpvp$zoomSensitivity(Args args) {
		double scale = VisualPvP.get(ZoomModule.class).sensitivityScale();
		if (scale != 1.0) {
			args.set(0, (double) args.get(0) * scale);
			args.set(1, (double) args.get(1) * scale);
		}
	}
}
