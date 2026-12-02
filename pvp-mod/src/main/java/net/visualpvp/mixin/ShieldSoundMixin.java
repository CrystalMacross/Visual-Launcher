package net.visualpvp.mixin;

import net.minecraft.client.multiplayer.ClientPacketListener;
import net.minecraft.network.protocol.game.ClientboundSoundPacket;
import net.visualpvp.modules.pvp.ShieldTweaksModule;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Shield-break sounds tell us when another player's shield was disabled by an axe. */
@Mixin(ClientPacketListener.class)
public abstract class ShieldSoundMixin {
	@Inject(method = "handleSoundEvent", at = @At("TAIL"))
	private void visualpvp$shieldBreak(ClientboundSoundPacket packet, CallbackInfo ci) {
		ShieldTweaksModule.onSound(packet.getSound(), packet.getX(), packet.getY(), packet.getZ());
	}
}
