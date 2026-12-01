package net.visualpvp.modules.visual;

import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.ModeSetting;
import net.visualpvp.setting.SliderSetting;

public class TimeChangerModule extends Module {
	private final ModeSetting preset = mode("Preset", "Custom", "Custom", "Day", "Sunset", "Night", "Sunrise");
	private final SliderSetting time = slider("Time", 6000, 0, 23999, 100).visibleWhen(() -> preset.is("Custom"));

	public TimeChangerModule() { super("Time Changer", "Client-side time of day", Category.VISUAL, false); }

	public long dayTime() {
		return switch (preset.get()) {
			case "Day" -> 6000;
			case "Sunset" -> 12500;
			case "Night" -> 18000;
			case "Sunrise" -> 23300;
			default -> time.i();
		};
	}
}
