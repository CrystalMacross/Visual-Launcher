package net.visualpvp.mixin;

import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.resources.Identifier;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.visual.NoPumpkinModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(Gui.class)
public abstract class GuiMixin {
	@Inject(method = "renderTextureOverlay", at = @At("HEAD"), cancellable = true)
	private void visualpvp$noPumpkin(GuiGraphics g, Identifier texture, float alpha, CallbackInfo ci) {
		NoPumpkinModule m = VisualPvP.get(NoPumpkinModule.class);
		if (!m.isEnabled()) return;
		String path = texture.getPath();
		if (path.contains("pumpkinblur") || (m.powderSnow.on() && path.contains("powder_snow_outline"))) ci.cancel();
	}
}
