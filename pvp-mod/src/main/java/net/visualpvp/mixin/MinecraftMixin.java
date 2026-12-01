package net.visualpvp.mixin;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.visualpvp.VisualPvP;
import net.visualpvp.gui.MainMenuScreen;
import net.visualpvp.modules.visual.MainMenuModule;
import org.jspecify.annotations.Nullable;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(Minecraft.class)
public abstract class MinecraftMixin {
	@Shadow public abstract void setScreen(@Nullable Screen screen);

	@Inject(method = "setScreen", at = @At("HEAD"), cancellable = true)
	private void visualpvp$mainMenu(@Nullable Screen screen, CallbackInfo ci) {
		if (screen instanceof TitleScreen && !MainMenuScreen.showVanilla && VisualPvP.modules() != null
			&& VisualPvP.get(MainMenuModule.class).isEnabled()) {
			ci.cancel();
			setScreen(new MainMenuScreen());
		}
	}
}
