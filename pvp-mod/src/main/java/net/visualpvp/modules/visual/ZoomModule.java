package net.visualpvp.modules.visual;

import net.visualpvp.VisualPvP;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.SliderSetting;
import net.visualpvp.util.FrameTimer;
import net.visualpvp.util.Render2D;

public class ZoomModule extends Module {
	private final SliderSetting factor = slider("Zoom Factor", 4, 1.5, 20, 0.5, "x");
	private final BoolSetting smooth = bool("Smooth Zoom", true);
	private final BoolSetting scroll = bool("Scroll To Adjust", true);
	private final BoolSetting cinematic = bool("Cinematic Camera", false);
	private final BoolSetting hideHand = bool("Hide Hand", true);

	private double scrollFactor = 1;
	private float current = 1f;
	private final FrameTimer timer = new FrameTimer();
	private boolean wasZooming;
	private boolean savedSmooth;

	public ZoomModule() { super("Zoom", "Hold C to zoom in (key in Controls)", Category.VISUAL, true); }

	public boolean isZooming() { return isEnabled() && mc.screen == null && VisualPvP.zoomKey.isDown(); }

	public boolean hideHand() { return isZooming() && hideHand.on(); }

	@Override
	public void onTick() {
		boolean z = isZooming();
		if (z && !wasZooming) {
			scrollFactor = 1;
			if (cinematic.on()) { savedSmooth = mc.options.smoothCamera; mc.options.smoothCamera = true; }
		} else if (!z && wasZooming && cinematic.on()) {
			mc.options.smoothCamera = savedSmooth;
		}
		wasZooming = z;
	}

	/** Returns true when the scroll was consumed. */
	public boolean onScroll(double amount) {
		if (!isZooming() || !scroll.on() || amount == 0) return false;
		scrollFactor *= amount > 0 ? 1.15 : 1 / 1.15;
		scrollFactor = Math.max(0.25, Math.min(scrollFactor, 50 / factor.get()));
		return true;
	}

	/** FOV divisor applied by the GameRenderer mixin. */
	public float divisor() {
		float target = isZooming() ? (float) (factor.get() * scrollFactor) : 1f;
		float dt = timer.tick();
		current = smooth.on() ? Render2D.approach(current, target, 14f, dt) : target;
		return Math.max(1f, current);
	}

	/** Mouse sensitivity multiplier while zoomed so aiming stays sane. */
	public double sensitivityScale() {
		return isZooming() ? 1.0 / Math.max(1f, current) : 1.0;
	}
}
