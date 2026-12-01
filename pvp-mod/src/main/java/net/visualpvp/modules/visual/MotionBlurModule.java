package net.visualpvp.modules.visual;

import net.minecraft.client.renderer.LevelTargetBundle;
import net.minecraft.client.renderer.PostChain;
import net.minecraft.resources.Identifier;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.SliderSetting;

/** Blends every frame with the previous ones (post-processing shader with a persistent buffer). */
public class MotionBlurModule extends Module {
	private final SliderSetting strength = slider("Strength", 50, 10, 90, 10, "%");
	private final BoolSetting onlyWhileMoving = bool("Only While Moving", false);

	public MotionBlurModule() { super("Motion Blur", "Smooth trails when turning and moving", Category.VISUAL, false); }

	private boolean active() {
		if (!isEnabled() || mc.player == null) return false;
		if (!onlyWhileMoving.on()) return true;
		var d = mc.player.getDeltaMovement();
		float turn = Math.abs(mc.player.getYRot() - mc.player.yRotO) + Math.abs(mc.player.getXRot() - mc.player.xRotO);
		return d.horizontalDistanceSqr() > 0.001 || turn > 0.5f;
	}

	/** Called by the GameRenderer mixin right after the world was rendered. */
	public void apply(com.mojang.blaze3d.resource.GraphicsResourceAllocator allocator) {
		if (!active()) return;
		Identifier id = Identifier.fromNamespaceAndPath("visualpvp", "motion_blur_" + strength.i());
		PostChain chain = mc.getShaderManager().getPostChain(id, LevelTargetBundle.MAIN_TARGETS);
		if (chain != null) chain.process(mc.getMainRenderTarget(), allocator);
	}
}
