package net.visualpvp.mixin;

import com.mojang.blaze3d.platform.NativeImage;
import net.minecraft.client.renderer.texture.DynamicTexture;
import net.minecraft.client.renderer.texture.OverlayTexture;
import net.visualpvp.hooks.HurtColorTarget;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;

@Mixin(OverlayTexture.class)
public abstract class OverlayTextureMixin implements HurtColorTarget {
	@Shadow @Final private DynamicTexture texture;

	@Override
	public void visualpvp$setHurtColor(int argb) {
		NativeImage img = texture.getPixels();
		if (img == null) return;
		for (int y = 0; y < 8; y++) {
			for (int x = 0; x < 16; x++) img.setPixel(x, y, argb);
		}
		texture.upload();
	}
}
