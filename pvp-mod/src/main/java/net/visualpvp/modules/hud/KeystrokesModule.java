package net.visualpvp.modules.hud;

import net.minecraft.client.KeyMapping;
import net.minecraft.client.gui.GuiGraphics;
import net.visualpvp.hud.HudModule;
import net.visualpvp.hud.HudStyle;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.setting.SliderSetting;
import net.visualpvp.ui.Colors;
import net.visualpvp.ui.Draw;
import net.visualpvp.ui.Theme;
import net.visualpvp.ui.Type;
import net.visualpvp.util.CpsTracker;
import net.visualpvp.util.FrameTimer;

public class KeystrokesModule extends HudModule {
	private final BoolSetting showMouse = bool("Mouse Buttons", true);
	private final BoolSetting showCps = bool("Show CPS", true).visibleWhen(showMouse::on);
	private final BoolSetting showSpace = bool("Space Bar", true);
	private final ColorSetting idle = color("Background", 0x00000000);
	private final ColorSetting pressed = color("Pressed", 0xF0FFFFFF);
	private final ColorSetting text = color("Text", 0xFFEDEEF2);
	private final ColorSetting pressedText = color("Pressed Text", 0xFF0C0D11);
	private final BoolSetting useAccent = bool("Accent Pressed Color", true);
	private final SliderSetting radius = slider("Corner Radius", 5, 0, 8, 1);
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
			key(g, 4, o.keyAttack, "LMB", 0, y, half, k, dt);
			key(g, 5, o.keyUse, "RMB", half + gap, y, full - half - gap, k, dt);
			if (showCps.on()) {
				cps(g, CpsTracker.left() + " CPS", 0, y, half, k, 4);
				cps(g, CpsTracker.right() + " CPS", half + gap, y, full - half - gap, k, 5);
			}
			y += k + gap;
		}
		if (showSpace.on()) {
			key(g, 6, o.keyJump, null, 0, y, full, 13, dt);
			y += 13;
		} else {
			y -= gap;
		}
		width = full;
		height = y;
	}

	private int pressColor() {
		return useAccent.on() ? Colors.withAlpha(Theme.accent(), pressed.alpha()) : pressed.color();
	}

	private int pressTextColor() {
		return useAccent.on() ? Theme.onAccent() : pressedText.color();
	}

	private void key(GuiGraphics g, int idx, KeyMapping km, String label, int x, int y, int w, int h, float dt) {
		anim[idx] = Draw.approach(anim[idx], km.isDown() ? 1f : 0f, fade.f(), dt);
		float t = anim[idx];
		int r = radius.i();
		Draw.round(g, x, y, w, h, r, Colors.lerp(idle.color(), pressColor(), t));
		int edge = idle.alpha() < 0x20 ? 0x50FFFFFF : HudStyle.EDGE;
		Draw.border(g, x, y, w, h, Math.max(1, r), Colors.lerp(edge, 0x30FFFFFF, t));
		int tc = Colors.lerp(text.color(), pressTextColor(), t);
		if (label == null) {
			int bw = Math.min(w - 20, 28);
			Draw.round(g, x + (w - bw) / 2, y + h / 2 - 1, bw, 2, 1, tc);
			return;
		}
		boolean withCps = (idx == 4 || idx == 5) && showCps.on();
		float top = withCps ? y + 5 : y + (h - Type.LABEL.cap()) / 2f;
		Type.LABEL.centered(g, label, x + w / 2f, top, tc, t < 0.5f && idle.alpha() < 0x80);
	}

	private void cps(GuiGraphics g, String s, int x, int y, int w, int h, int idx) {
		int tc = Colors.lerp(Colors.fade(text.color(), 0.6f), Colors.fade(pressTextColor(), 0.8f), anim[idx]);
		Type.CAPTION.centered(g, s, x + w / 2f, y + h - 8, tc, anim[idx] < 0.5f && idle.alpha() < 0x80);
	}
}
