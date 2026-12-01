package net.visualpvp.modules.utility;

import net.minecraft.client.gui.screens.DeathScreen;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.SliderSetting;

/** Respawns automatically after a short delay. */
public class AutoRespawnModule extends Module {
	private final SliderSetting delay = slider("Delay", 10, 0, 60, 1, " ticks");
	private int ticks;

	public AutoRespawnModule() { super("Auto Respawn", "Respawns you automatically after death", Category.UTILITY, false); }

	@Override
	public void onTick() {
		if (mc.player == null || !(mc.screen instanceof DeathScreen) || !mc.player.isDeadOrDying()) {
			ticks = 0;
			return;
		}
		if (++ticks >= delay.i()) {
			ticks = 0;
			mc.player.respawn();
		}
	}
}
