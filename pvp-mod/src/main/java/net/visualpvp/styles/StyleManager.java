package net.visualpvp.styles;

import com.google.gson.*;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.SharedConstants;
import net.minecraft.client.Minecraft;
import net.minecraft.server.packs.PackType;
import net.minecraft.server.packs.repository.PackRepository;
import net.visualpvp.VisualPvP;

import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.stream.Stream;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;

/**
 * Uploaded style packs (resource pack .zips) and the per-category choice. Applying builds the
 * resource pack "3434 Styles" from just the files of each chosen category and reloads resources.
 */
public final class StyleManager {
	public static final String DEFAULT = "Default";
	public static final String PACK_FOLDER = "3434 Styles";
	public static final String PACK_ID = "file/" + PACK_FOLDER;
	private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();
	private static final Pattern REFERENCE = Pattern.compile("\"(?:minecraft:)?((?:item|block|entity)/[a-z0-9_./-]+)\"");

	/** One uploaded pack and how many files it has per category. */
	public record StylePack(String fileName, String name, Map<StyleCategory, Integer> counts, long addedMs) {
		public boolean has(StyleCategory c) { return counts.getOrDefault(c, 0) > 0; }
		/** Added within the last three days. */
		public boolean isNew() { return System.currentTimeMillis() - addedMs < 3L * 24 * 3600 * 1000; }
	}

	private static final Map<StyleCategory, String> SELECTION = new EnumMap<>(StyleCategory.class);
	private static List<StylePack> packs = new ArrayList<>();
	/** "CATEGORY:file.zip" (or "CATEGORY:Default") entries. */
	private static final Set<String> FAVORITES = new LinkedHashSet<>();
	private static final Map<String, Map<StyleCategory, String>> PRESETS = new LinkedHashMap<>();

	private StyleManager() {}

	public static Path folder() { return FabricLoader.getInstance().getConfigDir().resolve("3434-client").resolve("styles"); }
	private static Path selectionFile() { return FabricLoader.getInstance().getConfigDir().resolve("3434-client").resolve("styles.json"); }
	private static Path output() { return Minecraft.getInstance().getResourcePackDirectory().resolve(PACK_FOLDER); }

	// ------------------------------------------------------------------ packs

	public static List<StylePack> packs() { return packs; }

	/** Rescan the styles folder. */
	public static void refresh() {
		List<StylePack> found = new ArrayList<>();
		try {
			Files.createDirectories(folder());
			try (Stream<Path> files = Files.list(folder())) {
				for (Path p : files.filter(f -> f.toString().toLowerCase(Locale.ROOT).endsWith(".zip")).sorted().toList()) {
					StylePack pack = scan(p);
					if (pack != null) found.add(pack);
				}
			}
		} catch (IOException e) {
			VisualPvP.LOGGER.error("Could not read style packs", e);
		}
		packs = found;
		// forget choices whose pack is gone
		SELECTION.entrySet().removeIf(e -> packs.stream().noneMatch(p -> p.fileName().equals(e.getValue())));
	}

	private static StylePack scan(Path zip) {
		Map<StyleCategory, Integer> counts = new EnumMap<>(StyleCategory.class);
		try (ZipFile zf = new ZipFile(zip.toFile())) {
			for (Enumeration<? extends ZipEntry> en = zf.entries(); en.hasMoreElements(); ) {
				ZipEntry e = en.nextElement();
				String rel = relative(e.getName());
				if (e.isDirectory() || rel == null) continue;
				StyleCategory c = categoryOf(rel);
				if (c != null) counts.merge(c, 1, Integer::sum);
			}
		} catch (IOException e) {
			VisualPvP.LOGGER.warn("Not a valid zip: {}", zip.getFileName());
			return null;
		}
		String file = zip.getFileName().toString();
		long added;
		try { added = Files.getLastModifiedTime(zip).toMillis(); } catch (IOException e) { added = 0; }
		return new StylePack(file, file.substring(0, file.length() - 4), counts, added);
	}

	/** Copy dropped .zip files into the styles folder. Returns how many were added. */
	public static int importFiles(List<Path> files) {
		int n = 0;
		for (Path p : files) {
			if (!p.toString().toLowerCase(Locale.ROOT).endsWith(".zip") || !Files.isRegularFile(p)) continue;
			try {
				Files.createDirectories(folder());
				Files.copy(p, folder().resolve(p.getFileName().toString()), StandardCopyOption.REPLACE_EXISTING);
				n++;
			} catch (IOException e) {
				VisualPvP.LOGGER.error("Could not import {}", p, e);
			}
		}
		refresh();
		return n;
	}

	public static void delete(StylePack pack) {
		try {
			Files.deleteIfExists(folder().resolve(pack.fileName()));
		} catch (IOException e) {
			VisualPvP.LOGGER.error("Could not delete {}", pack.fileName(), e);
		}
		refresh();
		saveSelection();
	}

	// ------------------------------------------------------------------ selection

	public static String selected(StyleCategory c) { return SELECTION.getOrDefault(c, DEFAULT); }

	public static void select(StyleCategory c, String packFile) {
		if (packFile == null || DEFAULT.equals(packFile)) SELECTION.remove(c); else SELECTION.put(c, packFile);
		saveSelection();
	}

	public static Map<StyleCategory, String> selection() { return Collections.unmodifiableMap(SELECTION); }

	/** Styles available for a category: "Default" plus every pack that has files for it. */
	public static List<String> styles(StyleCategory c) {
		List<String> list = new ArrayList<>();
		list.add(DEFAULT);
		for (StylePack p : packs) if (p.has(c)) list.add(p.fileName());
		return list;
	}

	public static Optional<StylePack> pack(String file) { return packs.stream().filter(p -> p.fileName().equals(file)).findFirst(); }

	public static String displayName(String style) { return DEFAULT.equals(style) ? "Vanilla" : style.replaceFirst("(?i)\\.zip$", ""); }

	// ------------------------------------------------------------------ favorites & presets

	public static boolean isFavorite(StyleCategory c, String style) { return FAVORITES.contains(c.name() + ":" + style); }

	public static void toggleFavorite(StyleCategory c, String style) {
		String k = c.name() + ":" + style;
		if (!FAVORITES.remove(k)) FAVORITES.add(k);
		saveSelection();
	}

	public static int favoriteCount(StyleCategory c) {
		return (int) styles(c).stream().filter(s -> isFavorite(c, s)).count();
	}

	public static Set<String> presets() { return PRESETS.keySet(); }

	public static String savePreset() {
		int i = 1;
		while (PRESETS.containsKey("Preset " + i)) i++;
		String name = "Preset " + i;
		PRESETS.put(name, new EnumMap<>(SELECTION.isEmpty() ? new EnumMap<>(StyleCategory.class) : SELECTION));
		saveSelection();
		return name;
	}

	public static void loadPreset(String name) {
		Map<StyleCategory, String> p = PRESETS.get(name);
		if (p == null) return;
		SELECTION.clear();
		SELECTION.putAll(p);
		saveSelection();
	}

	public static void deletePreset(String name) {
		PRESETS.remove(name);
		saveSelection();
	}

	public static void resetAll() {
		SELECTION.clear();
		saveSelection();
	}

	public static void loadSelection() {
		SELECTION.clear();
		FAVORITES.clear();
		PRESETS.clear();
		try {
			if (Files.exists(selectionFile())) {
				JsonObject o = JsonParser.parseString(Files.readString(selectionFile())).getAsJsonObject();
				for (StyleCategory c : StyleCategory.values()) {
					if (o.has(c.name())) SELECTION.put(c, o.get(c.name()).getAsString());
				}
				if (o.has("favorites")) o.getAsJsonArray("favorites").forEach(e -> FAVORITES.add(e.getAsString()));
				if (o.has("presets")) {
					for (Map.Entry<String, JsonElement> pe : o.getAsJsonObject("presets").entrySet()) {
						Map<StyleCategory, String> sel = new EnumMap<>(StyleCategory.class);
						for (Map.Entry<String, JsonElement> ce : pe.getValue().getAsJsonObject().entrySet()) {
							try { sel.put(StyleCategory.valueOf(ce.getKey()), ce.getValue().getAsString()); } catch (IllegalArgumentException ignored) {}
						}
						PRESETS.put(pe.getKey(), sel);
					}
				}
			}
		} catch (IOException | RuntimeException e) {
			VisualPvP.LOGGER.error("Could not read style selection", e);
		}
		refresh();
	}

	private static void saveSelection() {
		JsonObject o = new JsonObject();
		SELECTION.forEach((c, f) -> o.addProperty(c.name(), f));
		JsonArray favs = new JsonArray();
		FAVORITES.forEach(favs::add);
		o.add("favorites", favs);
		JsonObject presets = new JsonObject();
		PRESETS.forEach((name, sel) -> {
			JsonObject p = new JsonObject();
			sel.forEach((c, f) -> p.addProperty(c.name(), f));
			presets.add(name, p);
		});
		o.add("presets", presets);
		try {
			Files.createDirectories(selectionFile().getParent());
			Files.writeString(selectionFile(), GSON.toJson(o));
		} catch (IOException e) {
			VisualPvP.LOGGER.error("Could not save style selection", e);
		}
	}

	// ------------------------------------------------------------------ build + apply

	/** Build the combined pack and make it the top resource pack. Returns the number of files written. */
	public static int apply(boolean enabled) {
		int written = 0;
		try {
			clearOutput();
			if (enabled && !SELECTION.isEmpty()) {
				written = build();
			}
		} catch (IOException e) {
			VisualPvP.LOGGER.error("Could not build the styles pack", e);
		}
		activate(enabled && written > 0);
		return written;
	}

	private static void clearOutput() throws IOException {
		Path out = output();
		if (!Files.exists(out)) return;
		// only ever delete inside our own generated pack folder
		try (Stream<Path> walk = Files.walk(out)) {
			for (Path p : walk.sorted(Comparator.reverseOrder()).toList()) {
				if (p.startsWith(out)) Files.deleteIfExists(p);
			}
		}
	}

	private static int build() throws IOException {
		Path out = output();
		Files.createDirectories(out);
		int written = 0;
		for (StyleCategory c : StyleCategory.values()) {
			String file = SELECTION.get(c);
			if (file == null) continue;
			Path zip = folder().resolve(file);
			if (!Files.exists(zip)) continue;
			written += copyCategory(zip, c, out);
		}
		writeMeta(out);
		return written;
	}

	/** Copy a category's files plus the textures/models they reference from the same pack. */
	private static int copyCategory(Path zip, StyleCategory c, Path out) throws IOException {
		int n = 0;
		try (ZipFile zf = new ZipFile(zip.toFile())) {
			Map<String, ZipEntry> byPath = new HashMap<>();
			for (Enumeration<? extends ZipEntry> en = zf.entries(); en.hasMoreElements(); ) {
				ZipEntry e = en.nextElement();
				String rel = relative(e.getName());
				if (!e.isDirectory() && rel != null) byPath.put(rel, e);
			}
			Deque<String> queue = new ArrayDeque<>();
			Set<String> done = new HashSet<>();
			for (String rel : byPath.keySet()) if (c == categoryOf(rel)) queue.add(rel);
			while (!queue.isEmpty()) {
				String rel = queue.poll();
				if (!done.add(rel)) continue;
				ZipEntry e = byPath.get(rel);
				if (e == null) continue;
				byte[] data;
				try (InputStream in = zf.getInputStream(e)) { data = in.readAllBytes(); }
				Path target = out.resolve(rel).normalize();
				if (!target.startsWith(out)) continue; // no path tricks from inside a zip
				Files.createDirectories(target.getParent());
				Files.write(target, data);
				n++;
				if (rel.endsWith(".json")) {
					Matcher m = REFERENCE.matcher(new String(data, StandardCharsets.UTF_8));
					while (m.find()) {
						String ref = m.group(1);
						queue.add("assets/minecraft/textures/" + ref + ".png");
						queue.add("assets/minecraft/textures/" + ref + ".png.mcmeta");
						queue.add("assets/minecraft/models/" + ref + ".json");
					}
				}
				if (rel.endsWith(".png")) queue.add(rel + ".mcmeta");
			}
		}
		return n;
	}

	private static void writeMeta(Path out) throws IOException {
		int format = SharedConstants.getCurrentVersion().packVersion(PackType.CLIENT_RESOURCES).major();
		JsonObject pack = new JsonObject();
		pack.addProperty("description", "3434 Client styles");
		pack.addProperty("min_format", format);
		pack.addProperty("max_format", format);
		JsonObject root = new JsonObject();
		root.add("pack", pack);
		Files.writeString(out.resolve("pack.mcmeta"), GSON.toJson(root));
		try (InputStream icon = StyleManager.class.getResourceAsStream("/assets/visualpvp/icon.png")) {
			if (icon != null) Files.copy(icon, out.resolve("pack.png"), StandardCopyOption.REPLACE_EXISTING);
		}
	}

	/** Put the styles pack on top of the selected resource packs (or remove it) and reload. */
	private static void activate(boolean on) {
		Minecraft mc = Minecraft.getInstance();
		PackRepository repo = mc.getResourcePackRepository();
		repo.reload();
		List<String> selected = new ArrayList<>(repo.getSelectedIds());
		selected.remove(PACK_ID);
		if (on && repo.isAvailable(PACK_ID)) selected.add(PACK_ID);
		repo.setSelected(selected);
		mc.options.updateResourcePacks(repo);
		mc.options.save();
		mc.reloadResourcePacks();
	}

	// ------------------------------------------------------------------ preview textures

	/** Raw bytes of the first existing texture (paths relative to assets/minecraft/textures/), or null. */
	public static byte[] readTexture(String packFile, List<String> candidates) {
		Path zip = folder().resolve(packFile);
		if (!Files.exists(zip)) return null;
		try (ZipFile zf = new ZipFile(zip.toFile())) {
			Map<String, ZipEntry> byPath = new HashMap<>();
			for (Enumeration<? extends ZipEntry> en = zf.entries(); en.hasMoreElements(); ) {
				ZipEntry e = en.nextElement();
				String rel = relative(e.getName());
				if (rel != null && !e.isDirectory()) byPath.put(rel, e);
			}
			for (String c : candidates) {
				ZipEntry e = byPath.get("assets/minecraft/textures/" + c);
				if (e != null) try (InputStream in = zf.getInputStream(e)) { return in.readAllBytes(); }
			}
		} catch (IOException e) {
			VisualPvP.LOGGER.warn("Could not read preview from {}", packFile);
		}
		return null;
	}

	// ------------------------------------------------------------------ paths

	/** Path from "assets/minecraft/..." on, wherever the pack root sits inside the zip; null for other files. */
	static String relative(String entry) {
		String name = entry.replace('\\', '/');
		int i = name.indexOf("assets/minecraft/");
		return i < 0 ? null : name.substring(i);
	}

	static StyleCategory categoryOf(String rel) {
		String[] parts = rel.split("/");
		if (parts.length < 4) return null;
		String kind = parts[2];
		if (!kind.equals("textures") && !kind.equals("models") && !kind.equals("items") && !kind.equals("blockstates")) return null;
		String base = parts[parts.length - 1];
		int dot = base.indexOf('.');
		if (dot > 0) base = base.substring(0, dot);
		for (StyleCategory c : StyleCategory.values()) if (c.matches(base)) return c;
		return null;
	}
}
