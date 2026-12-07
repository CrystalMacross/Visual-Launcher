package net.cpvpessentials.feature;

import com.mojang.blaze3d.platform.NativeImage;
import com.mojang.blaze3d.resource.GraphicsResourceAllocator;

import net.cpvpessentials.CpvpEssentials;
import net.cpvpessentials.config.CpvpConfig;
import net.minecraft.client.Minecraft;
import net.minecraft.client.renderer.LevelTargetBundle;
import net.minecraft.client.renderer.PostChain;
import net.minecraft.client.renderer.texture.DynamicTexture;
import net.minecraft.resources.Identifier;

/**
 * "Motion Blur": a post processing pass that mixes every new frame with the previous result
 * (see {@code assets/cpvpessentials/post_effect/motion_blur.json}).
 *
 * <p>The blend factor is handed to the shader through a 1x1 texture so it can change every frame. It is
 * corrected for the frame rate: the trail fades in the same time at 60 FPS and at 500 FPS.
 */
public final class MotionBlur {
	private static final Identifier POST_CHAIN = CpvpEssentials.id("motion_blur");
	/** {@code "location": "cpvpessentials:motion_blur_param"} in the post effect resolves to this texture id. */
	private static final Identifier PARAM_TEXTURE = CpvpEssentials.id("textures/effect/motion_blur_param.png");

	private static DynamicTexture param;
	private static int writtenValue = -1;
	private static long lastFrameNanos;
	private static boolean broken;

	private MotionBlur() {
	}

	/** Called by the GameRenderer mixin right after the world was drawn, before the HUD and menus. */
	@SuppressWarnings("deprecation") // PostChain.process is what vanilla itself uses for its post effects in 1.21.11
	public static void render(Minecraft minecraft, GraphicsResourceAllocator allocator) {
		CpvpConfig config = CpvpConfig.get();
		long now = System.nanoTime();
		if (!config.motionBlur || broken) {
			lastFrameNanos = 0L;
			return;
		}
		float dt = lastFrameNanos == 0L ? Float.MAX_VALUE : (now - lastFrameNanos) / 1_000_000_000f;
		lastFrameNanos = now;

		try {
			if (param == null) {
				param = new DynamicTexture(() -> "CPVP Essentials motion blur parameter", 1, 1, false);
				minecraft.getTextureManager().register(PARAM_TEXTURE, param);
			}
			// First frame after a pause (or after turning it on): start from the current picture.
			float keep = dt > 0.25f ? 0f : keepFactor(config.motionBlurStrength / 100f, dt);
			int value = Math.round(keep * 255f);
			if (value != writtenValue) {
				NativeImage image = param.getPixels();
				if (image != null) {
					image.setPixel(0, 0, 0xFF000000 | (value << 16) | (value << 8) | value);
					param.upload();
				}
				writtenValue = value;
			}
			PostChain chain = minecraft.getShaderManager().getPostChain(POST_CHAIN, LevelTargetBundle.MAIN_TARGETS);
			if (chain == null) {
				broken = true;
				CpvpEssentials.LOGGER.error("Motion blur shader could not be loaded, motion blur is disabled for this session");
				return;
			}
			chain.process(minecraft.getMainRenderTarget(), allocator);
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
