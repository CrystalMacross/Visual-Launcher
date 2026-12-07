package net.cpvpessentials.feature;

import com.mojang.blaze3d.platform.NativeImage;

import net.cpvpessentials.CpvpEssentials;
import net.cpvpessentials.config.CpvpConfig;
import net.minecraft.client.renderer.texture.DynamicTexture;

/**
 * "Damage Tint": recolours the red flash players and mobs get when they are hurt, by rewriting the game's
 * 16x16 overlay texture. (There is no red vignette around the screen: the edges of the screen stay clean.)
 */
public final class DamageTint {
	/** Vanilla hurt overlay pixel: red with alpha 0xB2, which means "30 % red". */
	private static final int VANILLA_HURT_PIXEL = 0xB2FF0000;

	private static DynamicTexture overlay;
	/** Key of what is currently written into the overlay texture; -1 = vanilla / untouched. */
	private static long writtenKey = -1L;
	private static boolean failedOnce;

	private DamageTint() {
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
		boolean custom = config.damageTint;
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
