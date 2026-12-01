package net.visualpvp.mixin;

import net.minecraft.client.renderer.culling.Frustum;
import net.minecraft.client.renderer.debug.DebugRenderer;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.pvp.HitboxModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(DebugRenderer.class)
public abstract class DebugRendererMixin {
	/** Hitboxes are emitted as world gizmos, alongside vanilla's debug shapes. */
	@Inject(method = "emitGizmos", at = @At("TAIL"))
	private void visualpvp$hitboxes(Frustum frustum, double x, double y, double z, float partialTick, CallbackInfo ci) {
		HitboxModule m = VisualPvP.get(HitboxModule.class);
		if (m.isEnabled()) m.emit(frustum, partialTick);
	}
}
