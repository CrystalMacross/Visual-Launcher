package net.visualpvp.mixin;

import net.minecraft.client.Camera;
import net.minecraft.client.renderer.LevelRenderer;
import net.minecraft.client.renderer.ViewArea;
import net.minecraft.client.renderer.chunk.RenderRegionCache;
import net.minecraft.client.renderer.chunk.SectionRenderDispatcher;
import net.minecraft.client.renderer.state.LevelRenderState;
import net.visualpvp.prediction.AnchorPrediction;
import org.jspecify.annotations.Nullable;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(LevelRenderer.class)
public abstract class LevelRendererPredictionMixin {
	@Shadow private @Nullable ViewArea viewArea;
	@Shadow private @Nullable SectionRenderDispatcher sectionRenderDispatcher;

	/** Rebuild the sections around a detonated anchor right now instead of a few frames later. */
	@Inject(method = "compileSections", at = @At("HEAD"))
	private void visualpvp$hiddenAnchorsNow(Camera camera, CallbackInfo ci) {
		long[] sections = AnchorPrediction.takeUrgentSections();
		if (sections.length == 0 || viewArea == null || sectionRenderDispatcher == null) return;
		RenderRegionCache cache = new RenderRegionCache();
		for (long section : sections) {
			SectionRenderDispatcher.RenderSection rs = ((ViewAreaAccessor) viewArea).visualpvp$getRenderSection(section);
			if (rs != null && rs.isDirty()) {
				sectionRenderDispatcher.rebuildSectionSync(rs, cache);
				rs.setNotDirty();
			}
		}
	}

	@Inject(method = "extractBlockOutline", at = @At("TAIL"))
	private void visualpvp$noOutlineOnHiddenAnchor(Camera camera, LevelRenderState state, CallbackInfo ci) {
		if (state.blockOutlineRenderState != null && AnchorPrediction.isHidden(state.blockOutlineRenderState.pos())) {
			state.blockOutlineRenderState = null;
		}
	}
}
