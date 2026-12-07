package net.cpvpessentials.gui;

import java.util.List;

import net.cpvpessentials.config.CpvpConfig;
import net.cpvpessentials.feature.TotemTweaks;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;

/** Builds the module pages of the menu and binds them to {@link CpvpConfig}. */
final class Modules {
	/** Tint colours: red, crimson, orange, gold, crystal pink, violet, cyan, white. */
	private static final int[] TINT_COLORS = { 0xFF1E2D, 0xC8102E, 0xFF7A1A, 0xFFC531, 0xE24BFF, 0x8B5CF6, 0x22D3EE, 0xFFFFFF };
	/** Hit flash colours on entities: vanilla red first. */
	private static final int[] HIT_COLORS = { 0xFF0000, 0xFF4FA3, 0xFF8A00, 0xFFE600, 0x39FF6A, 0x22D3EE, 0x7C5CFF, 0xFFFFFF };

	private Modules() {
	}

	private static String percent(int value) {
		return value + "%";
	}

	static List<Module> create() {
		CpvpConfig c = CpvpConfig.get();

		Module crystalOptimizer = new Module("crystal_optimizer", () -> new ItemStack(Items.END_CRYSTAL),
				() -> c.crystalOptimizer, v -> c.crystalOptimizer = v, (cfg, def) -> {
					cfg.crystalOptimizer = def.crystalOptimizer;
					cfg.crystalGhostProtection = def.crystalGhostProtection;
				})
				.toggle("crystal_ghost_protection", () -> c.crystalGhostProtection, v -> c.crystalGhostProtection = v)
				.info("crystal_optimizer");

		Module anchorOptimizer = new Module("anchor_optimizer", () -> new ItemStack(Items.RESPAWN_ANCHOR),
				() -> c.anchorOptimizer, v -> c.anchorOptimizer = v, (cfg, def) -> cfg.anchorOptimizer = def.anchorOptimizer)
				.info("anchor_optimizer");

		Module explosionSounds = new Module("no_explosion_sounds", () -> new ItemStack(Items.NOTE_BLOCK),
				() -> c.noExplosionSounds, v -> c.noExplosionSounds = v, (cfg, def) -> {
					cfg.noExplosionSounds = def.noExplosionSounds;
					cfg.explosionVolume = def.explosionVolume;
				})
				.slider("explosion_volume", 0, 100, () -> c.explosionVolume, v -> c.explosionVolume = v,
						v -> v == 0 ? Component.translatable("cpvpessentials.value.muted").getString() : percent(v))
				.info("explosion_sounds");

		Module explosionParticles = new Module("no_explosion_particles", () -> new ItemStack(Items.TNT),
				() -> c.noExplosionParticles, v -> c.noExplosionParticles = v, (cfg, def) -> {
					cfg.noExplosionParticles = def.noExplosionParticles;
					cfg.hideExplosionDebris = def.hideExplosionDebris;
				})
				.toggle("hide_explosion_debris", () -> c.hideExplosionDebris, v -> c.hideExplosionDebris = v)
				.info("explosion_particles");

		Module lowFire = new Module("low_fire", () -> new ItemStack(Items.CAMPFIRE),
				() -> c.lowFire, v -> c.lowFire = v, (cfg, def) -> {
					cfg.lowFire = def.lowFire;
					cfg.fireLowering = def.fireLowering;
					cfg.fireOpacity = def.fireOpacity;
				})
				.info("low_fire_overridden").onlyIf(() -> c.noFire)
				.slider("fire_lowering", 0, 100, () -> c.fireLowering, v -> c.fireLowering = v, Modules::percent)
				.slider("fire_opacity", 10, 100, () -> c.fireOpacity, v -> c.fireOpacity = v, Modules::percent);

		Module noFire = new Module("no_fire", () -> new ItemStack(Items.WATER_BUCKET),
				() -> c.noFire, v -> c.noFire = v, (cfg, def) -> {
					cfg.noFire = def.noFire;
					cfg.hideEntityFire = def.hideEntityFire;
				})
				.toggle("hide_entity_fire", () -> c.hideEntityFire, v -> c.hideEntityFire = v)
				.info("no_fire");

		Module motionBlur = new Module("motion_blur", () -> new ItemStack(Items.ENDER_PEARL),
				() -> c.motionBlur, v -> c.motionBlur = v, (cfg, def) -> {
					cfg.motionBlur = def.motionBlur;
					cfg.motionBlurStrength = def.motionBlurStrength;
				})
				.slider("motion_blur_strength", 5, 100, () -> c.motionBlurStrength, v -> c.motionBlurStrength = v, Modules::percent)
				.info("motion_blur");

		Module damageTint = new Module("damage_tint", () -> new ItemStack(Items.RED_DYE),
				() -> c.damageTint, v -> c.damageTint = v, (cfg, def) -> {
					cfg.damageTint = def.damageTint;
					cfg.damageTintScreen = def.damageTintScreen;
					cfg.damageTintHealth = def.damageTintHealth;
					cfg.damageTintStrength = def.damageTintStrength;
					cfg.damageTintFlash = def.damageTintFlash;
					cfg.damageTintColor = def.damageTintColor;
					cfg.damageTintEntities = def.damageTintEntities;
					cfg.hitColor = def.hitColor;
					cfg.hitStrength = def.hitStrength;
				})
				.toggle("damage_tint_screen", () -> c.damageTintScreen, v -> c.damageTintScreen = v)
				.slider("damage_tint_health", 1, 20, () -> c.damageTintHealth, v -> c.damageTintHealth = v,
						v -> (v % 2 == 0 ? Integer.toString(v / 2) : (v / 2) + ".5") + " ❤")
				.onlyIf(() -> c.damageTintScreen)
				.toggle("damage_tint_flash", () -> c.damageTintFlash, v -> c.damageTintFlash = v)
				.slider("damage_tint_strength", 10, 100, () -> c.damageTintStrength, v -> c.damageTintStrength = v, Modules::percent)
				.color("damage_tint_color", TINT_COLORS, () -> c.damageTintColor, v -> c.damageTintColor = v)
				.toggle("damage_tint_entities", () -> c.damageTintEntities, v -> c.damageTintEntities = v)
				.color("hit_color", HIT_COLORS, () -> c.hitColor, v -> c.hitColor = v).onlyIf(() -> c.damageTintEntities)
				.slider("hit_strength", 0, 100, () -> c.hitStrength, v -> c.hitStrength = v, Modules::percent)
				.onlyIf(() -> c.damageTintEntities);

		Module totemTweaks = new Module("totem_tweaks", () -> new ItemStack(Items.TOTEM_OF_UNDYING),
				() -> c.totemTweaks, v -> c.totemTweaks = v, (cfg, def) -> {
					cfg.totemTweaks = def.totemTweaks;
					cfg.totemAnimation = def.totemAnimation;
					cfg.totemAnimationScale = def.totemAnimationScale;
					cfg.totemParticles = def.totemParticles;
					cfg.totemParticleAmount = def.totemParticleAmount;
					cfg.totemSound = def.totemSound;
					cfg.popCounter = def.popCounter;
				})
				.toggle("totem_animation", () -> c.totemAnimation, v -> c.totemAnimation = v)
				.slider("totem_animation_scale", 10, 100, () -> c.totemAnimationScale, v -> c.totemAnimationScale = v, Modules::percent)
				.onlyIf(() -> c.totemAnimation)
				.toggle("totem_particles", () -> c.totemParticles, v -> c.totemParticles = v)
				.slider("totem_particle_amount", 5, 100, () -> c.totemParticleAmount, v -> c.totemParticleAmount = v, Modules::percent)
				.onlyIf(() -> c.totemParticles)
				.toggle("totem_sound", () -> c.totemSound, v -> c.totemSound = v)
				.toggle("pop_counter", () -> c.popCounter, v -> c.popCounter = v)
				.button("pop_counter_reset", () -> {
					TotemTweaks.reset();
					TotemTweaks.chat(Component.translatable("cpvpessentials.pop.reset"));
				});

		// The two optimizers (gameplay) first, then the visual tweaks in the order of the mod's feature list.
		return List.of(crystalOptimizer, anchorOptimizer, explosionSounds, lowFire, explosionParticles, noFire, motionBlur,
				damageTint, totemTweaks);
	}
}
