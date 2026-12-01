package net.visualpvp.mixin;

import net.minecraft.client.Minecraft;
import net.minecraft.client.renderer.ItemInHandRenderer;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.visualpvp.modules.visual.TotemTweaksModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** A new totem in either hand appears instantly instead of playing the lower-and-raise animation. */
@Mixin(ItemInHandRenderer.class)
public abstract class ItemInHandRendererMixin {
	@Shadow private ItemStack mainHandItem;
	@Shadow private ItemStack offHandItem;
	@Shadow private float mainHandHeight;
	@Shadow private float oMainHandHeight;
	@Shadow private float offHandHeight;
	@Shadow private float oOffHandHeight;

	@Inject(method = "tick", at = @At("TAIL"))
	private void visualpvp$noTotemEquip(CallbackInfo ci) {
		if (!TotemTweaksModule.active() || !TotemTweaksModule.get().noEquipAnimation.on()) return;
		var player = Minecraft.getInstance().player;
		if (player == null || player.isHandsBusy()) return;
		ItemStack off = player.getOffhandItem();
		if (off.is(Items.TOTEM_OF_UNDYING)) {
			offHandItem = off;
			offHandHeight = oOffHandHeight = 1f;
		}
		ItemStack main = player.getMainHandItem();
		if (main.is(Items.TOTEM_OF_UNDYING)) {
			mainHandItem = main;
			mainHandHeight = oMainHandHeight = 1f;
		}
	}
}
