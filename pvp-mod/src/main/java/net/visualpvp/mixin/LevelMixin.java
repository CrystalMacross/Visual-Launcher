package net.visualpvp.mixin;

import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.world.level.Level;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.visual.ClearWeatherModule;
import net.visualpvp.modules.visual.TimeChangerModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(Level.class)
public abstract class LevelMixin {
	@Inject(method = "getDayTime", at = @At("HEAD"), cancellable = true)
	private void visualpvp$time(CallbackInfoReturnable<Long> cir) {
		if (!((Object) this instanceof ClientLevel) || VisualPvP.modules() == null) return;
		TimeChangerModule t = VisualPvP.get(TimeChangerModule.class);
		if (t.isEnabled()) cir.setReturnValue(t.dayTime());
	}

	@Inject(method = {"getRainLevel", "getThunderLevel"}, at = @At("HEAD"), cancellable = true)
	private void visualpvp$weather(float delta, CallbackInfoReturnable<Float> cir) {
		if (!((Object) this instanceof ClientLevel) || VisualPvP.modules() == null) return;
		if (VisualPvP.get(ClearWeatherModule.class).isEnabled()) cir.setReturnValue(0f);
	}
}
