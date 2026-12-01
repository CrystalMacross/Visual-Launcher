package net.visualpvp.mixin;

import net.minecraft.client.gui.components.ChatComponent;
import net.minecraft.network.chat.Component;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.utility.ChatTimestampsModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.ModifyVariable;

@Mixin(ChatComponent.class)
public abstract class ChatComponentMixin {
	/** Every chat line (system and player chat) goes through this overload. */
	@ModifyVariable(method = "addMessage(Lnet/minecraft/network/chat/Component;Lnet/minecraft/network/chat/MessageSignature;Lnet/minecraft/client/GuiMessageTag;)V",
		at = @At("HEAD"), argsOnly = true)
	private Component visualpvp$timestamp(Component message) {
		if (VisualPvP.modules() == null) return message;
		ChatTimestampsModule m = VisualPvP.get(ChatTimestampsModule.class);
		return m.isEnabled() ? m.decorate(message) : message;
	}
}
