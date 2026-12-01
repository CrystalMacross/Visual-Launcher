package net.visualpvp.modules.utility;

import net.minecraft.ChatFormatting;
import net.minecraft.network.chat.Component;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ModeSetting;

import java.time.LocalTime;
import java.time.format.DateTimeFormatter;
import java.util.Locale;

/** Puts the time in front of every chat line. Applied by the chat mixin. */
public class ChatTimestampsModule extends Module {
	private final ModeSetting format = mode("Format", "24h", "24h", "12h");
	private final BoolSetting seconds = bool("Seconds", false);

	public ChatTimestampsModule() { super("Chat Timestamps", "Time in front of each chat line", Category.UTILITY, false); }

	public Component decorate(Component message) {
		String pattern = format.is("24h") ? (seconds.on() ? "HH:mm:ss" : "HH:mm") : (seconds.on() ? "h:mm:ss a" : "h:mm a");
		String time = LocalTime.now().format(DateTimeFormatter.ofPattern(pattern, Locale.ENGLISH));
		return Component.literal("[" + time + "] ").withStyle(ChatFormatting.GRAY).append(message);
	}
}
