package net.cpvpessentials.feature;

import com.mojang.blaze3d.platform.NativeImage;
import com.mojang.blaze3d.systems.RenderSystem;
import com.mojang.renderpearl.api.GpuFormat;
import com.mojang.renderpearl.api.device.GpuDevice;
import com.mojang.renderpearl.api.textures.GpuTexture;
import com.mojang.renderpearl.api.textures.GpuTextureView;

import net.cpvpessentials.CpvpEssentials;
import net.cpvpessentials.config.CpvpConfig;
import net.minecraft.util.ARGB;

/**
 * "Damage Tint" (Minecraft 26.4): recolours the red flash players and mobs get when they are hurt. 26.4 uploads the
 * game's 16x16 overlay texture once and keeps no copy of the pixels, so CPVP Essentials makes its own overlay
 * texture with the chosen colour and hands it out instead of the vanilla one. (There is no red vignette around the
 * screen: the edges of the screen stay clean.)
 */
public final class DamageTint {
	/** Texture usage flags of the vanilla overlay texture (copy destination + texture binding). */
	private static final int USAGE = 5;

	private static GpuTexture texture;
	private static GpuTextureView view;
	/** Key of what is in the custom texture; -1 = no custom texture, the vanilla one is used. */
	private static long writtenKey = -1L;
	private static boolean failedOnce;

	private DamageTint() {
	}

	/** The overlay texture entities are drawn with: the custom one while Damage Tint is on. */
	public static GpuTextureView overlay(GpuTextureView vanilla) {
		return view != null ? view : vanilla;
	}

	/** Called every client tick; only touches the GPU when something changed. */
	public static void tick() {
		CpvpConfig config = CpvpConfig.get();
		boolean custom = config.damageTint;
		long key = custom ? ((long) (config.hitColor & 0xFFFFFF) << 8) | (config.hitStrength & 0xFF) : -1L;
		if (key == writtenKey) {
			return;
		}
		writtenKey = key;
		release();
		if (!custom) {
			return;
		}
		int alpha = Math.round((1f - config.hitStrength / 100f) * 255f);
		int hurtPixel = (alpha << 24) | (config.hitColor & 0xFFFFFF);
		try {
			GpuDevice device = RenderSystem.getDevice();
			GpuTexture created = device.createTexture(() -> "CPVP Essentials hit colour", USAGE, GpuFormat.RGBA8_UNORM, 16, 16, 1, 1);
			try (NativeImage pixels = new NativeImage(16, 16, false)) {
				for (int y = 0; y < 16; y++) {
					for (int x = 0; x < 16; x++) {
						// rows 0..7: hurt flash (our colour), rows 8..15: white creeper flash, as in vanilla
						pixels.setPixel(x, y, y < 8 ? hurtPixel : ARGB.white((int) ((1.0F - x / 15.0F * 0.75F) * 255.0F)));
					}
				}
				pixels.writeToGpuTexture(device.createCommandEncoder(), created);
			}
			texture = created;
			view = device.createTextureView(created);
		} catch (Exception e) {
			release();
			if (!failedOnce) {
				failedOnce = true;
				CpvpEssentials.LOGGER.error("Could not change the entity hit colour", e);
			}
		}
	}

	private static void release() {
		if (view != null) {
			view.close();
			view = null;
		}
		if (texture != null) {
			texture.close();
			texture = null;
		}
	}
}
