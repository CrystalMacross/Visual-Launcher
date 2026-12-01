package net.visualpvp.modules.utility;

import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.ModeSetting;

import java.util.Locale;

/** Sends "gg" when the server announces the end of a game. */
public class AutoGGModule extends Module {
	private static final String[] TRIGGERS = {
		"winner:", "1st killer", "you won", "victory!", "game over", "has won the game", "won the game", "#1 killer"
	};
	private final ModeSetting message = mode("Message", "gg", "gg", "GG", "good game", "gg wp");
	private long lastSent;

	public AutoGGModule() { super("Auto GG", "Says gg at the end of a match", Category.UTILITY, false); }

	public void onChat(String text) {
		if (mc.player == null || mc.getConnection() == null) return;
		String t = text.toLowerCase(Locale.ROOT);
		for (String trig : TRIGGERS) {
			if (t.contains(trig)) {
				long now = System.currentTimeMillis();
				if (now - lastSent < 5000) return;
				lastSent = now;
				mc.getConnection().sendChat(message.get());
				return;
			}
		}
	}
}
