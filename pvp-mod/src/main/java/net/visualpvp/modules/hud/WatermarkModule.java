package net.visualpvp.modules.hud;

import net.minecraft.client.gui.GuiGraphics;
import net.visualpvp.VisualPvP;
import net.visualpvp.hud.HudModule;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.util.Render2D;

public class WatermarkModule extends HudModule {
	private final BoolSetting showFps = bool("Show FPS", false);

	public WatermarkModule() { super("Watermark", "Client logo in the corner", false, 0.85, 0.01); }

	@Override
	public void render(GuiGraphics g, boolean editor) {
		String name = VisualPvP.NAME;
		String extra = showFps.on() ? "  " + mc.getFps() + " fps" : "";
		int w1 = Render2D.width(name), w2 = Render2D.width(extra);
		width = w1 + w2 + 14;
		height = 16;
		Render2D.rounded(g, 0, 0, width, height, 4, 0xC00C0C12);
		Render2D.gradientH(g, 3, height - 2, width - 6, 1, VisualPvP.accent(), VisualPvP.accent2());
		Render2D.text(g, name, 7, 4, VisualPvP.accent(), true);
		if (!extra.isEmpty()) Render2D.text(g, extra, 7 + w1, 4, 0xFFFFFFFF, true);
	}
}
