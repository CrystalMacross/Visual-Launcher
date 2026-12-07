package net.cpvpessentials.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Invoker;

import net.minecraft.world.entity.Entity;

/** Lets the Crystal Optimizer put a crystal back into the client world. */
@Mixin(Entity.class)
public interface EntityInvoker {
	@Invoker("unsetRemoved")
	void cpvpessentials$unsetRemoved();
}
