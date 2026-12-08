package net.cpvpboost.mixin;

import java.util.Collection;
import java.util.function.BiConsumer;

import org.jspecify.annotations.Nullable;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import com.mojang.blaze3d.buffers.GpuBuffer;
import com.mojang.blaze3d.opengl.GlBuffer;
import com.mojang.blaze3d.opengl.GlCommandEncoder;
import com.mojang.blaze3d.opengl.GlConst;
import com.mojang.blaze3d.opengl.GlDevice;
import com.mojang.blaze3d.opengl.GlRenderPass;
import com.mojang.blaze3d.opengl.GlRenderPipeline;
import com.mojang.blaze3d.opengl.GlStateManager;
import com.mojang.blaze3d.opengl.VertexArrayCache;
import com.mojang.blaze3d.systems.RenderPass;
import com.mojang.blaze3d.vertex.VertexFormat;

import net.cpvpboost.BoostConfig;
import net.cpvpboost.render.BoostStats;
import net.cpvpboost.render.FastDraw;

/**
 * Faster version of the loop that draws many buffers with one pipeline (used for all chunk sections, a few thousand
 * draws per frame). It does exactly the same OpenGL work as vanilla, minus what is redundant:
 * <ul>
 * <li>no new lambda and no hash map lookup per draw for the section uniform,</li>
 * <li>the vertex array object is bound once instead of once per draw,</li>
 * <li>the index buffer is only bound when it changes (almost all sections share one).</li>
 * </ul>
 */
@Mixin(GlCommandEncoder.class)
public abstract class GlCommandEncoderMixin {
	private static final int GL_ELEMENT_ARRAY_BUFFER = 34963;

	@Shadow
	@Final
	private GlDevice device;

	@Shadow
	private boolean trySetup(GlRenderPass pass, Collection<String> dynamicUniforms) {
		throw new AssertionError();
	}

	@Inject(method = "executeDrawMultiple", at = @At("HEAD"), cancellable = true)
	private <T> void cpvpboost$fastDrawMultiple(GlRenderPass pass, Collection<RenderPass.Draw<T>> draws,
			@Nullable GpuBuffer sharedIndexBuffer, VertexFormat.@Nullable IndexType sharedIndexType,
			Collection<String> dynamicUniforms, T userData, CallbackInfo ci) {
		if (!BoostConfig.fastChunkRendering) {
			return;
		}
		ci.cancel();
		if (!this.trySetup(pass, dynamicUniforms)) {
			return;
		}
		GlRenderPassAccessor state = (GlRenderPassAccessor) pass;
		GlRenderPipeline pipeline = state.cpvpboost$pipeline();
		VertexFormat format = pipeline.info().getVertexFormat();
		int mode = GlConst.toGl(pipeline.info().getVertexFormatMode());
		VertexArrayCache vertexArrays = this.device.vertexArrayCache();
		VertexFormat.IndexType fallbackType = sharedIndexType == null ? VertexFormat.IndexType.SHORT : sharedIndexType;
		FastDraw.Uploader uploader = new FastDraw.Uploader(pipeline.program());
		int boundIndexBuffer = -1;

		boolean wasActive = FastDraw.active;
		FastDraw.active = true;
		FastDraw.boundVertexArray = -1;
		try {
			for (RenderPass.Draw<T> draw : draws) {
				VertexFormat.IndexType indexType = draw.indexType() == null ? fallbackType : draw.indexType();
				pass.setIndexBuffer(draw.indexBuffer() == null ? sharedIndexBuffer : draw.indexBuffer(), indexType);
				pass.setVertexBuffer(draw.slot(), draw.vertexBuffer());
				GpuBuffer indexBuffer = state.cpvpboost$indexBuffer();
				GpuBuffer vertexBuffer = state.cpvpboost$vertexBuffers()[0];
				if (indexBuffer == null) {
					throw new IllegalStateException("Missing index buffer");
				}
				if (GlRenderPass.VALIDATION) {
					if (indexBuffer.isClosed()) {
						throw new IllegalStateException("Index buffer has been closed!");
					}
					if (vertexBuffer == null) {
						throw new IllegalStateException("Missing vertex buffer at slot 0");
					}
					if (vertexBuffer.isClosed()) {
						throw new IllegalStateException("Vertex buffer at slot 0 has been closed!");
					}
				}

				BiConsumer<T, RenderPass.UniformUploader> uniforms = draw.uniformUploaderConsumer();
				if (uniforms != null) {
					uniforms.accept(userData, uploader);
				}

				vertexArrays.bindVertexArray(format, (GlBuffer) vertexBuffer);
				int indexHandle = ((GlBufferAccessor) indexBuffer).cpvpboost$handle();
				if (indexHandle != boundIndexBuffer) {
					// The index buffer binding belongs to the vertex array object, which stays the same in this loop.
					GlStateManager._glBindBuffer(GL_ELEMENT_ARRAY_BUFFER, indexHandle);
					boundIndexBuffer = indexHandle;
				} else {
					BoostStats.skippedBinds++;
				}
				GlStateManager._drawElements(mode, draw.indexCount(), GlConst.toGl(indexType),
						(long) draw.firstIndex() * indexType.bytes);
				BoostStats.fastDrawCalls++;
			}
		} finally {
			FastDraw.active = wasActive;
			FastDraw.boundVertexArray = -1;
		}
	}
}
