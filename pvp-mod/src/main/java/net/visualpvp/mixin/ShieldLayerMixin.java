package net.visualpvp.mixin;

import com.mojang.blaze3d.vertex.PoseStack;
import net.minecraft.client.renderer.SubmitNodeCollector;
import net.minecraft.client.renderer.entity.layers.ItemInHandLayer;
import net.minecraft.client.renderer.entity.state.ArmedEntityRenderState;
import net.minecraft.client.renderer.item.ItemStackRenderState;
import net.minecraft.world.entity.HumanoidArm;
import net.minecraft.world.item.ItemStack;
import net.visualpvp.modules.pvp.ShieldTweaksModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Third-person held items: tell the shield renderer who is holding it. */
@Mixin(ItemInHandLayer.class)
public abstract class ShieldLayerMixin {
	@Inject(method = "submitArmWithItem", at = @At("HEAD"))
	private void visualpvp$holder(ArmedEntityRenderState state, ItemStackRenderState item, ItemStack stack, HumanoidArm arm, PoseStack pose,
		SubmitNodeCollector collector, int light, CallbackInfo ci) {
		Integer id = state.getData(ShieldTweaksModule.HOLDER);
		if (id != null && ShieldTweaksModule.isShield(stack)) ShieldTweaksModule.setHolder(id);
	}

	@Inject(method = "submitArmWithItem", at = @At("RETURN"))
	private void visualpvp$clear(ArmedEntityRenderState state, ItemStackRenderState item, ItemStack stack, HumanoidArm arm, PoseStack pose,
		SubmitNodeCollector collector, int light, CallbackInfo ci) {
		ShieldTweaksModule.clearHolder();
	}
}
