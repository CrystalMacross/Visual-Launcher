package net.visualpvp.modules.hud;

import net.minecraft.client.KeyMapping;
import net.minecraft.client.gui.GuiGraphics;
import net.visualpvp.VisualPvP;
import net.visualpvp.hud.HudModule;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.setting.SliderSetting;
import net.visualpvp.util.CpsTracker;
import net.visualpvp.util.FrameTimer;
import net.visualpvp.util.Render2D;

public class KeystrokesModule extends HudModule {
	private final BoolSetting showMouse = bool("Mouse Buttons", true);
	private final BoolSetting showCps = bool("Show CPS", true).visibleWhen(showMouse::on);
	private final BoolSetting showSpace = bool("Space Bar", true);
	private final ColorSetting idle = color("Background", 0x90101018);
	private final ColorSetting pressed = color("Pressed", 0xE0FFFFFF);
	private final ColorSetting text = color("Text", 0xFFFFFFFF);
	private final ColorSetting pressedText = color("Pressed Text", 0xFF101018);
	private final BoolSetting useAccent = bool("Accent Pressed Color", true);
	private final SliderSetting radius = slider("Corner Radius", 4, 0, 8, 1);
	private final SliderSetting fade = slider("Fade Speed", 18, 4, 40, 1);

	private final float[] anim = new float[7];
	private final FrameTimer timer = new FrameTimer();

	public KeystrokesModule() { super("Keystrokes", "Shows WASD, mouse and space presses", true, 0.005, 0.70); }

	@Override
	public void render(GuiGraphics g, boolean editor) {
		float dt = timer.tick();
		var o = mc.options;
		int k = 22, gap = 2;
		int full = k * 3 + gap * 2;
		int y = 0;
		key(g, 0, o.keyUp, "W", k + gap, y, k, k, dt);
		y += k + gap;
		key(g, 1, o.keyLeft, "A", 0, y, k, k, dt);
		key(g, 2, o.keyDown, "S", k + gap, y, k, k, dt);
		key(g, 3, o.keyRight, "D", (k + gap) * 2, y, k, k, dt);
		y += k + gap;
		if (showMouse.on()) {
			int half = (full - gap) / 2;
			String l = showCps.on() ? "LMB" : "LMB";
			key(g, 4, o.keyAttack, l, 0, y, half, k, dt);
			key(g, 5, o.keyUse, "RMB", half + gap, y, full - half - gap, k, dt);
			if (showCps.on()) {
				small(g, CpsTracker.left() + " CPS", 0, y, half, k, 4);
				small(g, CpsTracker.right() + " CPS", half + gap, y, full - half - gap, k, 5);
			}
			y += k + gap;
		}
		if (showSpace.on()) {
			key(g, 6, o.keyJump, null, 0, y, full, 12, dt);
			y += 12;
		} else {
			y -= gap;
		}
		width = full;
		height = y;
	}

	private int pressColor() {
		return useAccent.on() ? Render2D.withAlpha(VisualPvP.accent(), pressed.alpha()) : pressed.color();
	}

	private void key(GuiGraphics g, int idx, KeyMapping km, String label, int x, int y, int w, int h, float dt) {
		boolean down = km.isDown();
		anim[idx] = Render2D.approach(anim[idx], down ? 1f : 0f, fade.f(), dt);
		int bg = Render2D.lerpColor(idle.color(), pressColor(), anim[idx]);
		Render2D.rounded(g, x, y, w, h, radius.i(), bg);
		int tc = Render2D.lerpColor(text.color(), pressedText.color(), anim[idx]);
		if (label == null) {
			int bw = Math.min(w - 16, 30);
			Render2D.rect(g, x + (w - bw) / 2, y + h / 2 - 1, bw, 2, Render2D.opaque(tc));
			return;
		}
		boolean cps = (idx == 4 || idx == 5) && showCps.on();
		Render2D.centered(g, label, x + w / 2, y + (cps ? 4 : (h - 8) / 2), tc, false);
	}

	private void small(GuiGraphics g, String s, int x, int y, int w, int h, int idx) {
		int tc = Render2D.lerpColor(text.color(), pressedText.color(), anim[idx]);
		var pose = g.pose();
		pose.pushMatrix();
		pose.translate(x + w / 2f, y + h - 8);
		pose.scale(0.6f, 0.6f);
		Render2D.centered(g, s, 0, 0, tc, false);
		pose.popMatrix();
	}
}
