package net.visualpvp.mixin;

import com.mojang.blaze3d.platform.InputConstants;
import net.minecraft.client.KeyMapping;
import net.visualpvp.prediction.InstantClicks;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(KeyMapping.class)
public abstract class KeyMappingClickMixin {
	@Inject(method = "click", at = @At("TAIL"))
	private static void visualpvp$afterClick(InputConstants.Key key, CallbackInfo ci) {
		InstantClicks.onKeyPressed(key);
	}
}
