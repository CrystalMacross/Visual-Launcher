package net.visualpvp.hud;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.visualpvp.VisualPvP;
import net.visualpvp.gui.HudEditorScreen;

public final class HudRenderer {
	private HudRenderer() {}

	public static void render(GuiGraphics g) {
		Minecraft mc = Minecraft.getInstance();
		if (mc.player == null || mc.screen instanceof HudEditorScreen) return;
		if (mc.debugEntries.isOverlayVisible()) return;
		int sw = g.guiWidth(), sh = g.guiHeight();
		HudLayout.apply(sw, sh, false);
		for (HudModule h : VisualPvP.modules().hud()) {
			if (!h.isEnabled() || !h.shouldRender()) continue;
			draw(g, h, sw, sh, false);
		}
	}

	public static void draw(GuiGraphics g, HudModule h, int sw, int sh, boolean editor) {
		var pose = g.pose();
		pose.pushMatrix();
		pose.translate(h.screenX(sw), h.screenY(sh));
		float s = h.scale.f();
		pose.scale(s, s);
		try {
			h.render(g, editor);
		} catch (RuntimeException e) {
			VisualPvP.LOGGER.error("HUD element {} failed", h.name, e);
		}
		pose.popMatrix();
	}
}
