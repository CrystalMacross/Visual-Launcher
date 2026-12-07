package net.cpvpessentials.feature;

import com.mojang.blaze3d.platform.NativeImage;

import net.cpvpessentials.CpvpEssentials;
import net.cpvpessentials.config.CpvpConfig;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.client.renderer.texture.DynamicTexture;
import net.minecraft.resources.Identifier;
import net.minecraft.util.Mth;

/**
 * "Damage Tint".
 * <ul>
 * <li>Screen: a coloured vignette that grows while your health is low and flashes when you get hit.</li>
 * <li>Entities (optional): recolours the red flash players and mobs get when they are hurt, by rewriting
 * the game's 16x16 overlay texture.</li>
 * </ul>
 */
public final class DamageTint {
	private static final Identifier VIGNETTE = CpvpEssentials.id("textures/gui/damage_vignette.png");
	/** Vanilla hurt overlay pixel: red with alpha 0xB2, which means "30 % red". */
	private static final int VANILLA_HURT_PIXEL = 0xB2FF0000;

	private static float smoothed;
	private static long lastFrameNanos;

	private static DynamicTexture overlay;
	/** Key of what is currently written into the overlay texture; -1 = vanilla / untouched. */
	private static long writtenKey = -1L;
	private static boolean failedOnce;

	private DamageTint() {
	}

	// ---- screen tint ------------------------------------------------------------------------------

	public static void renderHud(GuiGraphics graphics, DeltaTracker deltaTracker) {
		CpvpConfig config = CpvpConfig.get();
		Minecraft minecraft = Minecraft.getInstance();
		LocalPlayer player = minecraft.player;

		long now = System.nanoTime();
		float dt = lastFrameNanos == 0L ? 0f : Math.min(0.25f, (now - lastFrameNanos) / 1_000_000_000f);
		lastFrameNanos = now;

		float target = 0f;
		if (config.damageTint && player != null && !player.isSpectator() && !player.isCreative()) {
			if (config.damageTintScreen) {
				float threshold = config.damageTintHealth;
				float health = player.getHealth();
				if (health < threshold) {
					float low = Mth.clamp((threshold - health) / threshold, 0f, 1f);
					// soft start, and a gentle heartbeat when it gets really dangerous
					target = 0.35f + 0.65f * low;
					if (low > 0.6f) {
						float beat = (float) Math.sin(now / 1_000_000_000.0 * 6.0);
						target *= 0.9f + 0.1f * beat;
					}
				}
			}
			if (config.damageTintFlash && player.hurtTime > 0 && player.hurtDuration > 0) {
				float hurt = (player.hurtTime - deltaTracker.getGameTimeDeltaPartialTick(false)) / player.hurtDuration;
				target = Math.max(target, Mth.clamp(hurt, 0f, 1f) * 0.85f);
			}
		}

		// Fast rise, slower fade so the edge breathes instead of blinking.
		float speed = target > smoothed ? 18f : 5f;
		smoothed += (target - smoothed) * (1f - (float) Math.exp(-speed * dt));
		if (target == 0f && smoothed < 0.004f) {
			smoothed = 0f;
		}

		float alpha = smoothed * config.damageTintStrength / 100f;
		if (alpha < 0.004f) {
			return;
		}
		int color = ((int) (Mth.clamp(alpha, 0f, 1f) * 255f) << 24) | (config.damageTintColor & 0xFFFFFF);
		int width = graphics.guiWidth();
		int height = graphics.guiHeight();
		graphics.blit(RenderPipelines.GUI_TEXTURED, VIGNETTE, 0, 0, 0f, 0f, width, height, 256, 256, 256, 256, color);
	}

	// ---- hit colour on entities -------------------------------------------------------------------

	/** Called by the OverlayTexture mixin when the game creates its overlay texture. */
	public static void captureOverlay(DynamicTexture texture) {
		overlay = texture;
		writtenKey = -1L;
	}

	/** Called every client tick; only touches the texture when something changed. */
	public static void tick() {
		DynamicTexture texture = overlay;
		if (texture == null) {
			return;
		}
		CpvpConfig config = CpvpConfig.get();
		boolean custom = config.damageTint && config.damageTintEntities;
		long key = custom ? ((long) (config.hitColor & 0xFFFFFF) << 8) | (config.hitStrength & 0xFF) : -1L;
		if (key == writtenKey) {
			return;
		}
		int pixel;
		if (custom) {
			int alpha = Math.round((1f - config.hitStrength / 100f) * 255f);
			pixel = (alpha << 24) | (config.hitColor & 0xFFFFFF);
		} else {
			pixel = VANILLA_HURT_PIXEL;
		}
		try {
			NativeImage image = texture.getPixels();
			if (image == null) {
				return;
			}
			// rows 0..7 are the hurt overlay, rows 8..15 the white creeper flash (left untouched)
			for (int y = 0; y < 8; y++) {
				for (int x = 0; x < 16; x++) {
					image.setPixel(x, y, pixel);
				}
			}
			texture.upload();
			writtenKey = key;
		} catch (Exception e) {
			if (!failedOnce) {
				failedOnce = true;
				CpvpEssentials.LOGGER.error("Could not change the entity hit colour", e);
			}
			writtenKey = key;
		}
	}
}
