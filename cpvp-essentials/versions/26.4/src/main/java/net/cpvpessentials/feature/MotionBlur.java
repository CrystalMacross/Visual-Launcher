package net.cpvpessentials.feature;

import com.mojang.blaze3d.pipeline.RenderTarget;
import com.mojang.blaze3d.platform.NativeImage;
import com.mojang.blaze3d.resource.GraphicsResourceAllocator;
import com.mojang.blaze3d.systems.RenderSystem;

import net.cpvpessentials.CpvpEssentials;
import net.cpvpessentials.config.CpvpConfig;
import net.minecraft.client.Minecraft;
import net.minecraft.client.renderer.LevelTargetBundle;
import net.minecraft.client.renderer.PostChain;
import net.minecraft.client.renderer.texture.TextureHandle;
import net.minecraft.resources.Identifier;

/**
 * "Motion Blur" (Minecraft 26.4): a post processing pass that mixes every new frame with the previous result
 * (see {@code assets/cpvpessentials/post_effect/motion_blur.json}).
 *
 * <p>The blend factor is handed to the shader through the 1x1 texture {@code textures/effect/motion_blur_param.png},
 * whose pixel is rewritten when the value changes. It is corrected for the frame rate: the trail fades in the same
 * time at 60 FPS and at 500 FPS.
 */
public final class MotionBlur {
	private static final Identifier POST_CHAIN = CpvpEssentials.id("motion_blur");
	private static final Identifier PARAM_TEXTURE = CpvpEssentials.id("textures/effect/motion_blur_param.png");

	private static int writtenValue = -1;
	private static long lastFrameNanos;
	private static boolean broken;

	private MotionBlur() {
	}

	/** Called by the GameRenderer mixin right after the world and the vanilla post effects, before HUD and menus. */
	public static void render(Minecraft minecraft, RenderTarget mainTarget, GraphicsResourceAllocator allocator) {
		CpvpConfig config = CpvpConfig.get();
		long now = System.nanoTime();
		if (!config.motionBlur || broken) {
			lastFrameNanos = 0L;
			return;
		}
		float dt = lastFrameNanos == 0L ? Float.MAX_VALUE : (now - lastFrameNanos) / 1_000_000_000f;
		lastFrameNanos = now;

		try {
			// First frame after a pause (or after turning it on): start from the current picture.
			float keep = dt > 0.25f ? 0f : keepFactor(config.motionBlurStrength / 100f, dt);
			int value = Math.round(keep * 255f);
			if (value != writtenValue) {
				TextureHandle param = minecraft.getTextureManager().getTexture(PARAM_TEXTURE);
				try (NativeImage pixel = new NativeImage(1, 1, false)) {
					pixel.setPixel(0, 0, 0xFF000000 | (value << 16) | (value << 8) | value);
					pixel.writeToGpuTexture(RenderSystem.getDevice().createCommandEncoder(), param.textureView().texture());
				}
				writtenValue = value;
			}
			PostChain chain = minecraft.getShaderManager().getPostChain(POST_CHAIN, LevelTargetBundle.MAIN_TARGETS);
			if (chain == null) {
				broken = true;
				CpvpEssentials.LOGGER.error("Motion blur shader could not be loaded, motion blur is disabled for this session");
				return;
			}
			chain.process(mainTarget, allocator);
		} catch (Exception e) {
			broken = true;
			CpvpEssentials.LOGGER.error("Motion blur failed, it is disabled for this session", e);
		}
	}

	/**
	 * How much of the previous picture stays in this frame. {@code strength} 0..1 is what the user picks;
	 * at 60 FPS it maps to 0.30..0.92, at other frame rates the same fade time is kept.
	 */
	static float keepFactor(float strength, float dt) {
		float keepAt60 = 0.30f + 0.62f * Math.max(0f, Math.min(1f, strength));
		double frames = Math.max(0.05, dt * 60.0);
		return (float) Math.min(0.985, Math.pow(keepAt60, frames));
	}
}
