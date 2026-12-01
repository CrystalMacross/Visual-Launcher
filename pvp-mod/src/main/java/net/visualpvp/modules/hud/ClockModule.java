package net.visualpvp.modules.hud;

import net.visualpvp.hud.TextHudModule;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ModeSetting;

import java.time.LocalTime;
import java.time.format.DateTimeFormatter;

public class ClockModule extends TextHudModule {
	private final ModeSetting format = mode("Format", "24h", "24h", "12h");
	private final BoolSetting seconds = bool("Seconds", false);

	public ClockModule() { super("Clock", "Real-world time", false, 0.005, 0.115); }

	@Override
	protected String getText(boolean editor) {
		String pattern = format.is("24h") ? (seconds.on() ? "HH:mm:ss" : "HH:mm") : (seconds.on() ? "h:mm:ss a" : "h:mm a");
		return LocalTime.now().format(DateTimeFormatter.ofPattern(pattern, java.util.Locale.ENGLISH));
	}
}
