package net.cpvpboost.render;

import org.lwjgl.opengl.GL32;

import com.mojang.blaze3d.buffers.GpuBufferSlice;
import com.mojang.blaze3d.opengl.GlProgram;
import com.mojang.blaze3d.opengl.Uniform;
import com.mojang.blaze3d.systems.RenderPass;

import net.cpvpboost.mixin.GlBufferAccessor;

/**
 * State of the fast chunk draw loop. While {@link #active} is set, binding the vertex array object that is already
 * bound is skipped (see {@code VertexArrayCacheMixin}); nothing else can change that binding between two draws of
 * the loop.
 */
public final class FastDraw {
	private static final int GL_UNIFORM_BUFFER = 35345;

	public static boolean active;
	public static int boundVertexArray = -1;

	private FastDraw() {
	}

	/**
	 * Uploads the per-draw uniform buffers (for chunks: the "ChunkSection" block with the section offset). Vanilla
	 * creates a new lambda and looks the uniform up in a hash map for every single draw; this one is created once per
	 * batch and remembers the last lookup.
	 */
	public static final class Uploader implements RenderPass.UniformUploader {
		private final GlProgram program;
		private String lastName;
		private int lastBinding = -1;

		public Uploader(GlProgram program) {
			this.program = program;
		}

		@Override
		public void upload(String name, GpuBufferSlice slice) {
			int binding;
			if (name == lastName) {
				binding = lastBinding;
			} else {
				binding = program.getUniform(name) instanceof Uniform.Ubo(int blockBinding) ? blockBinding : -1;
				lastName = name;
				lastBinding = binding;
			}
			if (binding >= 0) {
				GL32.glBindBufferRange(GL_UNIFORM_BUFFER, binding, ((GlBufferAccessor) slice.buffer()).cpvpboost$handle(),
						slice.offset(), slice.length());
			}
		}
	}
}
