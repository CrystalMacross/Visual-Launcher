package net.visualpvp.modules.hud;

import net.visualpvp.hud.TextHudModule;
import net.visualpvp.setting.BoolSetting;

public class SpeedModule extends TextHudModule {
	private final BoolSetting vertical = bool("Include Vertical", false);
	private double speed;
	private double px, py, pz;
	private boolean has;

	public SpeedModule() { super("Speed", "Movement speed in blocks per second", false, 0.005, 0.15); }

	@Override
	public void onTick() {
		if (mc.player == null) { has = false; return; }
		double x = mc.player.getX(), y = mc.player.getY(), z = mc.player.getZ();
		if (has) {
			double dx = x - px, dy = vertical.on() ? y - py : 0, dz = z - pz;
			speed = Math.sqrt(dx * dx + dy * dy + dz * dz) * 20.0;
		}
		px = x; py = y; pz = z; has = true;
	}

	@Override
	protected String getText(boolean editor) { return String.format(java.util.Locale.ROOT, "%.2f m/s", speed); }
}
