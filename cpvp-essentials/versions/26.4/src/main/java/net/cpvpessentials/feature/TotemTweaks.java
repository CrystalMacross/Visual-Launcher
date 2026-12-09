package net.cpvpessentials.feature;

import java.util.HashMap;
import java.util.Map;
import java.util.UUID;

import net.cpvpessentials.config.CpvpConfig;
import net.minecraft.ChatFormatting;
import net.minecraft.client.Minecraft;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.MutableComponent;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.player.Player;

/** "Totem Tweaks": pop animation, particles, sound and a pop counter for every player. */
public final class TotemTweaks {
	/** Entity event the server sends when a totem (or any death protection item) is used. */
	public static final byte EVENT_TOTEM = 35;
	/** Entity event the server sends when a living entity (players included) dies. */
	public static final byte EVENT_DEATH = 3;

	private static final int ACCENT = 0xE24BFF;
	private static final Map<UUID, Integer> POPS = new HashMap<>();

	private TotemTweaks() {
	}

	private static boolean active() {
		return CpvpConfig.get().totemTweaks;
	}

	public static boolean showAnimation() {
		return !active() || CpvpConfig.get().totemAnimation;
	}

	public static float animationScale() {
		return active() ? CpvpConfig.get().totemAnimationScale / 100f : 1f;
	}

	/** The totem particle emitter runs for {@code vanilla} ticks; fewer ticks means fewer particles. 0 = none. */
	public static int particleLifetime(int vanilla) {
		if (!active()) {
			return vanilla;
		}
		CpvpConfig config = CpvpConfig.get();
		if (!config.totemParticles) {
			return 0;
		}
		return Math.max(1, Math.round(vanilla * config.totemParticleAmount / 100f));
	}

	public static boolean playSound() {
		return !active() || CpvpConfig.get().totemSound;
	}

	/** How often this player popped since you joined the server (or since their last death). */
	public static int pops(UUID player) {
		return POPS.getOrDefault(player, 0);
	}

	public static void reset() {
		POPS.clear();
	}

	/** Called for every entity event packet, after the game handled it. */
	public static void onEntityEvent(Entity entity, byte event) {
		if (!(entity instanceof Player player)) {
			return;
		}
		if (event == EVENT_TOTEM) {
			int count = POPS.merge(player.getUUID(), 1, Integer::sum);
			if (active() && CpvpConfig.get().popCounter) {
				String key = count == 1 ? "cpvpessentials.pop.single" : "cpvpessentials.pop.multiple";
				chat(Component.translatable(key, name(player), number(count)));
			}
		} else if (event == EVENT_DEATH) {
			Integer count = POPS.remove(player.getUUID());
			if (count != null && count > 0 && active() && CpvpConfig.get().popCounter) {
				String key = count == 1 ? "cpvpessentials.pop.death.single" : "cpvpessentials.pop.death.multiple";
				chat(Component.translatable(key, name(player), number(count)));
			}
		}
	}

	private static Component name(Player player) {
		return player.getName().copy().withStyle(ChatFormatting.WHITE);
	}

	private static Component number(int count) {
		return Component.literal(Integer.toString(count)).withStyle(style -> style.withColor(ACCENT).withBold(true));
	}

	/** Prints a message with the CPVP prefix into the chat (only visible to you). */
	public static void chat(Component message) {
		Minecraft minecraft = Minecraft.getInstance();
		if (minecraft.gui == null) {
			return;
		}
		MutableComponent line = Component.empty()
				.append(Component.literal("CPVP").withStyle(style -> style.withColor(ACCENT).withBold(true)))
				.append(Component.literal(" » ").withStyle(ChatFormatting.DARK_GRAY))
				.append(message.copy().withStyle(ChatFormatting.GRAY));
		minecraft.gui.hud.getChat().addClientSystemMessage(line);
	}
}
