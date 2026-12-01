package net.visualpvp.config;

import com.google.gson.*;
import net.fabricmc.loader.api.FabricLoader;
import net.visualpvp.VisualPvP;
import net.visualpvp.hud.HudModule;
import net.visualpvp.module.Module;
import net.visualpvp.setting.Setting;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;

public final class ConfigManager {
	private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();
	private final Path file = FabricLoader.getInstance().getConfigDir().resolve("visual-pvp.json");

	public void load() {
		if (!Files.exists(file)) return;
		try {
			JsonObject root = JsonParser.parseString(Files.readString(file, StandardCharsets.UTF_8)).getAsJsonObject();
			JsonObject mods = root.getAsJsonObject("modules");
			if (mods == null) return;
			int version = root.has("version") ? root.get("version").getAsInt() : 1;
			for (Module m : VisualPvP.modules().all()) {
				JsonObject o = mods.getAsJsonObject(m.name);
				if (o == null) continue;
				if (o.has("key")) m.keybind = o.get("key").getAsInt();
				if (o.has("enabled") && !(m instanceof net.visualpvp.modules.utility.ThemeModule)) {
					m.restoreEnabled(o.get("enabled").getAsBoolean());
				}
				JsonObject s = o.getAsJsonObject("settings");
				if (s != null) {
					for (Setting<?> setting : m.getSettings()) {
						// v2: HUD elements became transparent with text shadow by default
						if (version < 2 && m instanceof HudModule && (setting.name.equals("Background") || setting.name.equals("Text Shadow"))) continue;
						JsonElement e = s.get(setting.name);
						if (e != null) {
							try { setting.load(e); } catch (RuntimeException ignored) {}
						}
					}
				}
				if (m instanceof HudModule h && o.has("x") && o.has("y")) {
					h.relX = o.get("x").getAsDouble();
					h.relY = o.get("y").getAsDouble();
					h.custom = !o.has("custom") || o.get("custom").getAsBoolean();
				}
			}
		} catch (IOException | RuntimeException e) {
			VisualPvP.LOGGER.error("Failed to load config", e);
		}
	}

	public void save() {
		JsonObject root = new JsonObject();
		root.addProperty("version", 2);
		JsonObject mods = new JsonObject();
		for (Module m : VisualPvP.modules().all()) {
			JsonObject o = new JsonObject();
			o.addProperty("enabled", m.isEnabled());
			o.addProperty("key", m.keybind);
			JsonObject s = new JsonObject();
			for (Setting<?> setting : m.getSettings()) s.add(setting.name, setting.save());
			o.add("settings", s);
			if (m instanceof HudModule h) {
				o.addProperty("custom", h.custom);
				o.addProperty("x", h.relX);
				o.addProperty("y", h.relY);
			}
			mods.add(m.name, o);
		}
		root.add("modules", mods);
		try {
			Files.createDirectories(file.getParent());
			Files.writeString(file, GSON.toJson(root), StandardCharsets.UTF_8);
		} catch (IOException e) {
			VisualPvP.LOGGER.error("Failed to save config", e);
		}
	}
}
