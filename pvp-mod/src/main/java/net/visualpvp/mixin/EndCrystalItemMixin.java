package net.visualpvp.mixin;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;
import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.item.EndCrystalItem;
import net.minecraft.world.item.context.UseOnContext;
import net.minecraft.world.level.Level;
import net.minecraft.world.phys.AABB;
import net.visualpvp.prediction.CrystalPrediction;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

import java.util.List;

@Mixin(EndCrystalItem.class)
public abstract class EndCrystalItemMixin {
	/** A crystal we already broke on screen must not block placing the next one there. */
	@WrapOperation(method = "useOn", at = @At(value = "INVOKE",
		target = "Lnet/minecraft/world/level/Level;getEntities(Lnet/minecraft/world/entity/Entity;Lnet/minecraft/world/phys/AABB;)Ljava/util/List;"))
	private List<Entity> visualpvp$ignorePending(Level level, Entity except, AABB box, Operation<List<Entity>> original) {
		List<Entity> entities = original.call(level, except, box);
		return level.isClientSide() && CrystalPrediction.hasPending()
			? entities.stream().filter(e -> !CrystalPrediction.isPending(e)).toList()
			: entities;
	}

	@Inject(method = "useOn", at = @At("RETURN"))
	private void visualpvp$predictPlacement(UseOnContext context, CallbackInfoReturnable<InteractionResult> cir) {
		if (cir.getReturnValue() instanceof InteractionResult.Success && context.getLevel() instanceof ClientLevel level
			&& context.getPlayer() == Minecraft.getInstance().player) {
			CrystalPrediction.onClientPlace(level, context.getClickedPos().above());
		}
	}
}
