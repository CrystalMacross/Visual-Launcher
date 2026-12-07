package net.cpvpessentials.config;

import java.io.IOException;
import java.io.Reader;
import java.io.Writer;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;

import net.cpvpessentials.CpvpEssentials;
import net.fabricmc.loader.api.FabricLoader;

/**
 * All settings of the mod. Saved as {@code config/cpvp-essentials.json}.
 * Fields are public on purpose: Gson reads and writes them directly and the GUI binds to them.
 */
public final class CpvpConfig {
	private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();
	private static final String FILE_NAME = "cpvp-essentials.json";

	private static CpvpConfig instance = new CpvpConfig();
	private static boolean dirty;
	private static long dirtySince;

	// ---- Crystal Optimizer ------------------------------------------------------------------------
	/** Remove a crystal on the client as soon as a hit that breaks it is sent. */
	public boolean crystalOptimizer = true;
	/** Put a crystal back if the server did not confirm that it broke. */
	public boolean crystalGhostProtection = true;

	// ---- Anchor Optimizer -------------------------------------------------------------------------
	/** Remove a charged respawn anchor on the client as soon as it is used to blow it up. */
	public boolean anchorOptimizer = true;

	// ---- No Explosion Sounds ----------------------------------------------------------------------
	public boolean noExplosionSounds = true;
	/** Volume of explosion sounds in percent while the module is on. 0 = completely silent. */
	public int explosionVolume = 0;

	// ---- No Explosion Particles -------------------------------------------------------------------
	public boolean noExplosionParticles = true;
	/** Also remove the smoke and poof particles that explosions spread over the blast radius. */
	public boolean hideExplosionDebris = true;

	// ---- Low Fire ---------------------------------------------------------------------------------
	public boolean lowFire = true;
	/** How far the fire overlay is moved down, in percent. 0 = vanilla height. */
	public int fireLowering = 60;
	/** Opacity of the fire overlay in percent of the vanilla opacity. */
	public int fireOpacity = 75;

	// ---- No Fire ----------------------------------------------------------------------------------
	public boolean noFire = false;
	/** Also hide the flames drawn on burning players and mobs. */
	public boolean hideEntityFire = false;

	// ---- Motion Blur ------------------------------------------------------------------------------
	public boolean motionBlur = false;
	/** Blur strength in percent. */
	public int motionBlurStrength = 45;

	// ---- Damage Tint ------------------------------------------------------------------------------
	public boolean damageTint = true;
	/** Red vignette that grows while your health is low. */
	public boolean damageTintScreen = true;
	/** The tint starts below this many health points (2 points = 1 heart). */
	public int damageTintHealth = 10;
	/** Maximum strength of the screen tint in percent. */
	public int damageTintStrength = 70;
	/** Short flash of the tint whenever you take damage. */
	public boolean damageTintFlash = true;
	/** RGB colour of the screen tint. */
	public int damageTintColor = 0xFF1E2D;
	/** Recolour the red flash that hurt players and mobs get. */
	public boolean damageTintEntities = false;
	/** RGB colour of the hit flash on entities. */
	public int hitColor = 0xFF0000;
	/** Strength of the hit flash on entities in percent (vanilla is 30). */
	public int hitStrength = 30;

	// ---- Totem Tweaks -----------------------------------------------------------------------------
	public boolean totemTweaks = true;
	/** Show the big totem that flies over the screen when you pop. */
	public boolean totemAnimation = true;
	/** Size of that animation in percent. */
	public int totemAnimationScale = 55;
	public boolean totemParticles = true;
	/** Amount of totem particles in percent. */
	public int totemParticleAmount = 60;
	public boolean totemSound = true;
	/** Write a chat line (only visible to you) every time a player pops a totem. */
	public boolean popCounter = true;

	// ---- GUI --------------------------------------------------------------------------------------
	/** Module page that was open last time. */
	public String lastPage = "crystal_optimizer";

	public static CpvpConfig get() {
		return instance;
	}

	public static Path path() {
		return FabricLoader.getInstance().getConfigDir().resolve(FILE_NAME);
	}

	public static void load() {
		Path path = path();
		if (Files.isRegularFile(path)) {
			try (Reader reader = Files.newBufferedReader(path, StandardCharsets.UTF_8)) {
				CpvpConfig loaded = GSON.fromJson(reader, CpvpConfig.class);
				if (loaded != null) {
					instance = loaded;
				}
			} catch (Exception e) {
				CpvpEssentials.LOGGER.warn("Could not read {}, using default settings", path, e);
				instance = new CpvpConfig();
			}
		}
		instance.sanitize();
		saveNow();
	}

	/** Marks the settings as changed. They are written to disk a moment later (see {@link #tick()}). */
	public static void markDirty() {
		if (!dirty) {
			dirty = true;
			dirtySince = System.currentTimeMillis();
		}
	}

	/** Called every client tick: saves at most once per second while settings are being changed. */
	public static void tick() {
		if (dirty && System.currentTimeMillis() - dirtySince > 1000L) {
			saveNow();
		}
	}

	public static void saveNow() {
		dirty = false;
		Path path = path();
		try {
			Files.createDirectories(path.getParent());
			Path tmp = path.resolveSibling(FILE_NAME + ".tmp");
			try (Writer writer = Files.newBufferedWriter(tmp, StandardCharsets.UTF_8)) {
				GSON.toJson(instance, writer);
			}
			try {
				Files.move(tmp, path, StandardCopyOption.REPLACE_EXISTING, StandardCopyOption.ATOMIC_MOVE);
			} catch (IOException atomicNotSupported) {
				Files.move(tmp, path, StandardCopyOption.REPLACE_EXISTING);
			}
		} catch (IOException e) {
			CpvpEssentials.LOGGER.warn("Could not save {}", path, e);
		}
	}

	/** Puts every value back into its valid range (the file may have been edited by hand). */
	public void sanitize() {
		explosionVolume = clamp(explosionVolume, 0, 100);
		fireLowering = clamp(fireLowering, 0, 100);
		fireOpacity = clamp(fireOpacity, 10, 100);
		motionBlurStrength = clamp(motionBlurStrength, 5, 100);
		damageTintHealth = clamp(damageTintHealth, 1, 20);
		damageTintStrength = clamp(damageTintStrength, 10, 100);
		damageTintColor &= 0xFFFFFF;
		hitColor &= 0xFFFFFF;
		hitStrength = clamp(hitStrength, 0, 100);
		totemAnimationScale = clamp(totemAnimationScale, 10, 100);
		totemParticleAmount = clamp(totemParticleAmount, 5, 100);
		if (lastPage == null) {
			lastPage = "crystal_optimizer";
		}
	}

	private static int clamp(int value, int min, int max) {
		return Math.max(min, Math.min(max, value));
	}
}
