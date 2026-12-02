package net.visualpvp.perf;

import net.minecraft.client.Minecraft;
import net.minecraft.client.renderer.blockentity.state.SignRenderState;
import net.minecraft.world.level.block.SignBlock;
import net.minecraft.world.phys.Vec3;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.visual.ZoomModule;

/**
 * Sign text is drawn as hundreds of glyph quads per sign. Text that faces away
 * from the camera, or is so far away that a line is under ~1.5 pixels tall,
 * cannot be read, so it is not submitted at all.
 */
public final class SignCulling {
	private SignCulling() {}

	private static final double MIN_LINE_PX = 1.5;

	public static boolean visible(SignRenderState state, SignBlock block, float textScale, boolean front) {
		Minecraft mc = Minecraft.getInstance();
		ZoomModule zoom = VisualPvP.get(ZoomModule.class);
		if (zoom != null && zoom.isZooming()) return true;
		Vec3 cam = mc.gameRenderer.getMainCamera().position();
		Vec3 c = block.getSignHitboxCenterPosition(state.blockState);
		double dx = cam.x - (state.blockPos.getX() + c.x);
		double dy = cam.y - (state.blockPos.getY() + c.y);
		double dz = cam.z - (state.blockPos.getZ() + c.z);
		double dist2 = dx * dx + dy * dy + dz * dz;

		double lineBlocks = state.textLineHeight * 0.015625 * textScale;
		double fov = Math.toRadians(Math.max(30, mc.options.fov().get()));
		double pxPerBlockAtOne = mc.getWindow().getHeight() / (2.0 * Math.tan(fov / 2.0));
		double maxDist = lineBlocks * pxPerBlockAtOne / MIN_LINE_PX;
		if (dist2 > maxDist * maxDist) return false;

		// which side of the sign plane the camera is on (small margin for edge-on views)
		double yaw = Math.toRadians(block.getYRotationDegrees(state.blockState));
		double side = -dx * Math.sin(yaw) + dz * Math.cos(yaw);
		return front ? side > -0.15 : side < 0.15;
	}
}
