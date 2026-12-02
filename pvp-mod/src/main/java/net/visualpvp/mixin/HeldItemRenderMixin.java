package net.visualpvp.mixin;

import com.mojang.blaze3d.vertex.PoseStack;
import net.minecraft.client.renderer.ItemInHandRenderer;
import net.minecraft.client.renderer.SubmitNodeCollector;
import net.minecraft.world.entity.HumanoidArm;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.item.ItemDisplayContext;
import net.minecraft.world.item.ItemStack;
import net.visualpvp.modules.pvp.ShieldTweaksModule;
import net.visualpvp.modules.visual.VfxModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** First-person held items: VFX effects, shield placement and the shield's holder for status colours. */
@Mixin(ItemInHandRenderer.class)
public abstract class HeldItemRenderMixin {
	@Inject(method = "renderItem", at = @At("HEAD"))
	private void visualpvp$beforeItem(LivingEntity entity, ItemStack stack, ItemDisplayContext ctx, PoseStack pose, SubmitNodeCollector collector, int light, CallbackInfo ci) {
		if (stack.isEmpty()) return;
		if (ShieldTweaksModule.isShield(stack)) ShieldTweaksModule.setHolder(entity.getId());
		if (!ctx.firstPerson()) return;
		boolean right = ctx == ItemDisplayContext.FIRST_PERSON_RIGHT_HAND;
		boolean main = right == (entity.getMainArm() == HumanoidArm.RIGHT);
		VfxModule.submit(pose, collector, entity, stack, main, right);
		if (ShieldTweaksModule.active() && ShieldTweaksModule.isShield(stack)) ShieldTweaksModule.get().transform(pose, entity);
	}

	@Inject(method = "renderItem", at = @At("RETURN"))
	private void visualpvp$afterItem(LivingEntity entity, ItemStack stack, ItemDisplayContext ctx, PoseStack pose, SubmitNodeCollector collector, int light, CallbackInfo ci) {
		ShieldTweaksModule.clearHolder();
	}
}
