package com.terraformersmc.modmenu.api;

/**
 * Compile-only copy of Mod Menu's API interface (only the part this mod uses).
 * It is NOT packed into the jar: at runtime the real class from Mod Menu is used, if Mod Menu is installed.
 */
public interface ModMenuApi {
	default ConfigScreenFactory<?> getModConfigScreenFactory() {
		return parent -> null;
	}
}
