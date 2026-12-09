package net.cpvpboost.mixin;

import org.jspecify.annotations.Nullable;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;

import net.cpvpboost.BoostConfig;
import net.cpvpboost.render.BoostStats;
import net.cpvpboost.render.Culling;
import net.minecraft.client.Camera;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.renderer.LevelRenderer;
import net.minecraft.client.renderer.culling.Frustum;
import net.minecraft.client.renderer.entity.EntityRenderDispatcher;
import net.minecraft.client.renderer.extract.LevelExtractor;
import net.minecraft.client.renderer.state.level.LevelRenderState;
import net.minecraft.world.entity.Entity;

/** 26.4: entities and particles are picked for a frame in the level extractor. */
@Mixin(LevelExtractor.class)
public abstract class LevelExtractorMixin {
	@Shadow
	@Final
	private LevelRenderer levelRenderer;

	@Inject(method = "extractVisibleEntities", at = @At("HEAD"))
	private void cpvpboost$beginFrame(Camera camera, Frustum frustum, DeltaTracker deltaTracker, LevelRenderState output,
			CallbackInfo ci) {
		BoostConfig.reloadIfChanged();
		Culling.beginFrame(this.levelRenderer.viewArea(), this.levelRenderer.sectionOcclusionGraph());
	}

	@Inject(method = "extractVisibleEntities", at = @At("TAIL"))
	private void cpvpboost$countEntities(Camera camera, Frustum frustum, DeltaTracker deltaTracker, LevelRenderState output,
			CallbackInfo ci) {
		BoostStats.frameEntitiesDrawn = output.entityRenderStates.size();
	}

	@Inject(method = "setLevel", at = @At("HEAD"))
	private void cpvpboost$levelChanged(@Nullable ClientLevel level, CallbackInfo ci) {
		Culling.reset();
	}

	@WrapOperation(method = "isEntityVisible", at = @At(value = "INVOKE", target = "Lnet/minecraft/client/renderer/entity/EntityRenderDispatcher;shouldRender(Lnet/minecraft/world/entity/Entity;Lnet/minecraft/client/renderer/culling/Frustum;DDDF)Z"))
	private boolean cpvpboost$cullHiddenEntities(EntityRenderDispatcher dispatcher, Entity entity, Frustum frustum,
			double camX, double camY, double camZ, float partialTicks, Operation<Boolean> original) {
		return original.call(dispatcher, entity, frustum, camX, camY, camZ, partialTicks) && !Culling.isEntityHidden(entity);
	}
}
