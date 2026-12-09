package net.cpvpessentials.mixin;

import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import com.mojang.blaze3d.pipeline.RenderTarget;
import com.mojang.blaze3d.resource.CrossFrameResourcePool;

import net.cpvpessentials.feature.MotionBlur;
import net.minecraft.client.Minecraft;
import net.minecraft.client.renderer.GameRenderer;

/** "Motion Blur" (26.4): runs right after the world and the vanilla post effects, before HUD and menus. */
@Mixin(GameRenderer.class)
public abstract class GameRendererMixin {
	@Shadow
	@Final
	private Minecraft minecraft;

	@Shadow
	@Final
	private RenderTarget mainRenderTarget;

	@Shadow
	@Final
	private CrossFrameResourcePool resourcePool;

	@Inject(method = "applyPostEffects", at = @At("TAIL"))
	private void cpvpessentials$motionBlur(CallbackInfo ci) {
		MotionBlur.render(this.minecraft, this.mainRenderTarget, this.resourcePool);
	}
}
