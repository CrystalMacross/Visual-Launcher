package net.cpvpessentials.compat;

import com.terraformersmc.modmenu.api.ConfigScreenFactory;
import com.terraformersmc.modmenu.api.ModMenuApi;

import net.cpvpessentials.gui.CpvpScreen;

/** Mod Menu integration: the "Configure" button opens the CPVP Essentials menu. Only loaded when Mod Menu is installed. */
public final class ModMenuCompat implements ModMenuApi {
	@Override
	public ConfigScreenFactory<?> getModConfigScreenFactory() {
		return CpvpScreen::new;
	}
}
