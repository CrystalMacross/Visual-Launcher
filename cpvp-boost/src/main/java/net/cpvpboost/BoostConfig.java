package net.cpvpboost;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import net.fabricmc.loader.api.FabricLoader;

/**
 * The switches of CPVP Boost, stored in {@code config/cpvp-boost.json}. The CPVP Launcher writes this file too, so it
 * is read again whenever it changes, also while the game is running. Unknown or broken values fall back to the
 * defaults (everything on).
 */
public final class BoostConfig {
	private static final Logger LOG = LoggerFactory.getLogger("CPVP Boost");
	private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();
	private static final long CHECK_INTERVAL_NS = 1_000_000_000L;

	/** Do not draw entities that are completely hidden behind blocks. */
	public static volatile boolean entityCulling = true;
	/** Do not draw particles that are completely hidden behind blocks. */
	public static volatile boolean particleCulling = true;
	/** Send chunk draws with fewer OpenGL calls and fewer temporary objects. */
	public static volatile boolean fastChunkRendering = true;

	private static Path file;
	private static long knownModified = Long.MIN_VALUE;
	private static long nextCheck;

	private BoostConfig() {
	}

	public static void load() {
		file = FabricLoader.getInstance().getConfigDir().resolve("cpvp-boost.json");
		if (!Files.exists(file)) {
			save();
		}
		read();
	}

	/** Reads the file again if it changed on disk. Cheap: looks at the file at most once per second. */
	public static void reloadIfChanged() {
		long now = System.nanoTime();
		if (file == null || now - nextCheck < 0) {
			return;
		}
		nextCheck = now + CHECK_INTERVAL_NS;
		try {
			if (Files.getLastModifiedTime(file).toMillis() != knownModified) {
				read();
			}
		} catch (IOException e) {
			// The file was deleted or is being replaced right now: keep the current values.
		}
	}

	private static void read() {
		try {
			knownModified = Files.getLastModifiedTime(file).toMillis();
			JsonElement root = JsonParser.parseString(Files.readString(file, StandardCharsets.UTF_8));
			if (!root.isJsonObject()) {
				return;
			}
			JsonObject json = root.getAsJsonObject();
			entityCulling = bool(json, "entityCulling", true);
			particleCulling = bool(json, "particleCulling", true);
			fastChunkRendering = bool(json, "fastChunkRendering", true);
		} catch (Exception e) {
			LOG.warn("Could not read {}, using the defaults: {}", file, e.toString());
		}
	}

	public static void save() {
		if (file == null) {
			return;
		}
		JsonObject json = new JsonObject();
		json.addProperty("entityCulling", entityCulling);
		json.addProperty("particleCulling", particleCulling);
		json.addProperty("fastChunkRendering", fastChunkRendering);
		try {
			Files.createDirectories(file.getParent());
			Path tmp = file.resolveSibling(file.getFileName() + ".tmp");
			Files.writeString(tmp, GSON.toJson(json), StandardCharsets.UTF_8);
			Files.move(tmp, file, StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE);
			knownModified = Files.getLastModifiedTime(file).toMillis();
		} catch (IOException e) {
			LOG.warn("Could not write {}: {}", file, e.toString());
		}
	}

	private static boolean bool(JsonObject json, String key, boolean fallback) {
		JsonElement value = json.get(key);
		if (value != null && value.isJsonPrimitive() && value.getAsJsonPrimitive().isBoolean()) {
			return value.getAsBoolean();
		}
		return fallback;
	}
}
