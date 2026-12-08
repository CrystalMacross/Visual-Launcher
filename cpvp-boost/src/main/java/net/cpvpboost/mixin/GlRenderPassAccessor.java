package net.cpvpboost.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

import com.mojang.blaze3d.buffers.GpuBuffer;
import com.mojang.blaze3d.opengl.GlRenderPass;
import com.mojang.blaze3d.opengl.GlRenderPipeline;

@Mixin(GlRenderPass.class)
public interface GlRenderPassAccessor {
	@Accessor("pipeline")
	GlRenderPipeline cpvpboost$pipeline();

	@Accessor("vertexBuffers")
	GpuBuffer[] cpvpboost$vertexBuffers();

	@Accessor("indexBuffer")
	GpuBuffer cpvpboost$indexBuffer();
}
