package net.visualpvp.modules.hud;

import net.minecraft.client.gui.GuiGraphics;
import net.visualpvp.VisualPvP;
import net.visualpvp.hud.HudModule;
import net.visualpvp.hud.HudStyle;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.ui.Theme;
import net.visualpvp.ui.Type;
import net.visualpvp.ui.Widgets;

public class WatermarkModule extends HudModule {
	private final BoolSetting showFps = bool("Show FPS", false);

	public WatermarkModule() { super("Watermark", "Client logo in the corner", false, 0.85, 0.01); }

	@Override
	public void render(GuiGraphics g, boolean editor) {
		String name = VisualPvP.NAME;
		String fps = showFps.on() ? mc.getFps() + " fps" : "";
		float w1 = Type.LABEL.width(name), w2 = fps.isEmpty() ? 0 : Type.MONO.width(fps) + 9;
		width = Math.round(w1 + w2) + 30;
		height = 18;
		HudStyle.panel(g, 0, 0, width, height, 0xD00C0D11);
		Widgets.logo(g, 4, 4, 10);
		Type.LABEL.draw(g, name, 19, (height - Type.LABEL.cap()) / 2f, Theme.TEXT);
		if (!fps.isEmpty()) {
			int sx = Math.round(19 + w1 + 4);
			net.visualpvp.ui.Draw.vline(g, sx, 5, 8, 0x26FFFFFF);
			Type.MONO.draw(g, fps, sx + 5, (height - Type.MONO.cap()) / 2f, Theme.TEXT_2);
		}
	}
}
