package net.visualpvp.mixin;

import net.minecraft.client.renderer.entity.state.ArmedEntityRenderState;
import net.minecraft.client.renderer.item.ItemModelResolver;
import net.minecraft.world.entity.LivingEntity;
import net.visualpvp.modules.pvp.ShieldTweaksModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Remembers which entity a render state belongs to, so third-person shields know their holder. */
@Mixin(ArmedEntityRenderState.class)
public abstract class ShieldHolderMixin {
	@Inject(method = "extractArmedEntityRenderState", at = @At("TAIL"))
	private static void visualpvp$holder(LivingEntity entity, ArmedEntityRenderState state, ItemModelResolver resolver, float partial, CallbackInfo ci) {
		state.setData(ShieldTweaksModule.HOLDER, entity.getId());
	}
}
