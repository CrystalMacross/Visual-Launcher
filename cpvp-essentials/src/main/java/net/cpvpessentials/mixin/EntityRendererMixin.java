package net.cpvpessentials.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import net.cpvpessentials.feature.FireTweaks;
import net.minecraft.client.renderer.entity.EntityRenderer;
import net.minecraft.client.renderer.entity.state.EntityRenderState;
import net.minecraft.world.entity.Entity;

/** No Fire option: hides the flames drawn on burning players and mobs. */
@Mixin(EntityRenderer.class)
public abstract class EntityRendererMixin {
	@Inject(
			method = "extractRenderState(Lnet/minecraft/world/entity/Entity;Lnet/minecraft/client/renderer/entity/state/EntityRenderState;F)V",
			at = @At("TAIL"))
	private void cpvpessentials$hideEntityFire(Entity entity, EntityRenderState state, float partialTick, CallbackInfo ci) {
		if (FireTweaks.hideEntityFire()) {
			state.displayFireAnimation = false;
		}
	}
}
