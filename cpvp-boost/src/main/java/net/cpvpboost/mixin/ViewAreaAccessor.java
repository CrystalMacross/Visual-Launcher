package net.cpvpboost.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Invoker;

import net.minecraft.client.renderer.ViewArea;
import net.minecraft.client.renderer.chunk.SectionRenderDispatcher;

@Mixin(ViewArea.class)
public interface ViewAreaAccessor {
	/** The render section at a packed section position, or {@code null} outside the view area. */
	@Invoker("getRenderSection")
	SectionRenderDispatcher.RenderSection cpvpboost$getRenderSection(long sectionPos);
}
