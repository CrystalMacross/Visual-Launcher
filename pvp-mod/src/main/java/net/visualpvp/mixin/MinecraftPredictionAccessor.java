package net.visualpvp.mixin;

import net.minecraft.client.Minecraft;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;
import org.spongepowered.asm.mixin.gen.Invoker;

@Mixin(Minecraft.class)
public interface MinecraftPredictionAccessor {
	@Invoker("startAttack") boolean visualpvp$startAttack();
	@Invoker("startUseItem") void visualpvp$startUseItem();
	@Accessor("rightClickDelay") int visualpvp$getRightClickDelay();
	@Accessor("rightClickDelay") void visualpvp$setRightClickDelay(int delay);
}
