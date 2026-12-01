package net.visualpvp.mixin;

import net.minecraft.client.Minecraft;
import net.minecraft.world.entity.Entity;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.visual.FreelookModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(Entity.class)
public abstract class EntityMixin {
	@Inject(method = "turn", at = @At("HEAD"), cancellable = true)
	private void visualpvp$freelook(double dx, double dy, CallbackInfo ci) {
		if ((Object) this != Minecraft.getInstance().player) return;
		FreelookModule f = VisualPvP.get(FreelookModule.class);
		if (f.isActive()) {
			f.turn(dx, dy);
			ci.cancel();
		}
	}
}
