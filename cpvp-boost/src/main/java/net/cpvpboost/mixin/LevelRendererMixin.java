package net.cpvpboost.mixin;

import org.joml.Matrix4f;
import org.joml.Matrix4fc;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;

import net.cpvpboost.BoostConfig;
import net.cpvpboost.render.BoostStats;
import net.cpvpboost.render.Culling;
import net.minecraft.client.Camera;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.renderer.LevelRenderer;
import net.minecraft.client.renderer.SectionOcclusionGraph;
import net.minecraft.client.renderer.ViewArea;
import net.minecraft.client.renderer.chunk.ChunkSectionsToRender;
import net.minecraft.client.renderer.culling.Frustum;
import net.minecraft.client.renderer.entity.EntityRenderDispatcher;
import net.minecraft.client.renderer.state.LevelRenderState;
import net.minecraft.util.Util;
import net.minecraft.world.entity.Entity;

@Mixin(LevelRenderer.class)
public abstract class LevelRendererMixin {
	@Shadow
	private ViewArea viewArea;

	@Shadow
	@Final
	private SectionOcclusionGraph sectionOcclusionGraph;

	/** One copy of the camera matrix shared by all sections of a frame (vanilla copies it once per section). */
	@Unique
	private Matrix4f cpvpboost$sectionMatrix;

	/** The clock, read once per frame instead of once per section. */
	@Unique
	private long cpvpboost$frameMillis;

	@Inject(method = "cullTerrain", at = @At("TAIL"))
	private void cpvpboost$beginFrame(Camera camera, Frustum frustum, boolean spectator, CallbackInfo ci) {
		BoostConfig.reloadIfChanged();
		Culling.beginFrame(this.viewArea, this.sectionOcclusionGraph);
	}

	@Inject(method = "setLevel", at = @At("HEAD"))
	private void cpvpboost$levelChanged(ClientLevel level, CallbackInfo ci) {
		Culling.reset();
	}

	@WrapOperation(method = "extractVisibleEntities", at = @At(value = "INVOKE", target = "Lnet/minecraft/client/renderer/entity/EntityRenderDispatcher;shouldRender(Lnet/minecraft/world/entity/Entity;Lnet/minecraft/client/renderer/culling/Frustum;DDD)Z"))
	private boolean cpvpboost$cullHiddenEntities(EntityRenderDispatcher dispatcher, Entity entity, Frustum frustum,
			double camX, double camY, double camZ, Operation<Boolean> original) {
		return original.call(dispatcher, entity, frustum, camX, camY, camZ) && !Culling.isEntityHidden(entity);
	}

	@Inject(method = "extractVisibleEntities", at = @At("TAIL"))
	private void cpvpboost$countEntities(Camera camera, Frustum frustum, DeltaTracker deltaTracker,
			LevelRenderState state, CallbackInfo ci) {
		BoostStats.frameEntitiesDrawn = state.entityRenderStates.size();
	}

	@Inject(method = "prepareChunkRenders", at = @At("HEAD"))
	private void cpvpboost$beginChunkPrep(Matrix4fc modelView, double camX, double camY, double camZ,
			CallbackInfoReturnable<ChunkSectionsToRender> cir) {
		if (BoostConfig.fastChunkRendering) {
			cpvpboost$sectionMatrix = new Matrix4f(modelView);
			cpvpboost$frameMillis = Util.getMillis();
		} else {
			cpvpboost$sectionMatrix = null;
		}
	}

	@WrapOperation(method = "prepareChunkRenders", at = @At(value = "NEW", target = "(Lorg/joml/Matrix4fc;)Lorg/joml/Matrix4f;"))
	private Matrix4f cpvpboost$shareSectionMatrix(Matrix4fc modelView, Operation<Matrix4f> original) {
		Matrix4f shared = cpvpboost$sectionMatrix;
		if (shared == null) {
			return original.call(modelView);
		}
		BoostStats.sharedMatrices++;
		return shared;
	}

	@WrapOperation(method = "prepareChunkRenders", at = @At(value = "INVOKE", target = "Lnet/minecraft/util/Util;getMillis()J"))
	private long cpvpboost$frameClock(Operation<Long> original) {
		return cpvpboost$sectionMatrix != null ? cpvpboost$frameMillis : original.call();
	}
}
