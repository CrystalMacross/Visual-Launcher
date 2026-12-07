package net.cpvpessentials.feature;

import java.util.Iterator;
import java.util.function.BiConsumer;

import it.unimi.dsi.fastutil.ints.Int2ObjectMap;
import it.unimi.dsi.fastutil.ints.Int2ObjectOpenHashMap;
import it.unimi.dsi.fastutil.ints.IntList;

import net.cpvpessentials.CpvpEssentials;
import net.cpvpessentials.config.CpvpConfig;
import net.cpvpessentials.mixin.EntityInvoker;
import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.multiplayer.ClientPacketListener;
import net.minecraft.client.multiplayer.PlayerInfo;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.core.Holder;
import net.minecraft.core.registries.Registries;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.entity.ai.attributes.Attribute;
import net.minecraft.world.entity.ai.attributes.AttributeInstance;
import net.minecraft.world.entity.ai.attributes.AttributeModifier;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.minecraft.world.entity.boss.enderdragon.EndCrystal;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.enchantment.EnchantmentHelper;
import net.minecraft.world.item.enchantment.Enchantments;

/**
 * Crystal Optimizer: an end crystal you hit disappears on your screen right away instead of one round trip to the
 * server later. The crosshair then already points at the obsidian behind it, so the next crystal can be placed at
 * once - even in the same tick. Crystal PvP feels like 0 ping.
 *
 * <p>Only hits that really break the crystal count. The server breaks a crystal whenever the hit deals damage, so that
 * damage is worked out here the way the server does it: weapon, Strength, Weakness and Sharpness. The client cannot
 * simply ask the game for it, because weapon and effect bonuses are only applied on the server.
 *
 * <p>Nothing extra is sent to the server and it keeps the last word: if it does not confirm the hit in time (an
 * invulnerable crystal, a hit that was rejected, ...), the crystal is put back ("ghost crystal" protection).
 */
public final class CrystalOptimizer {
	private record Pending(EndCrystal crystal, ClientLevel level, long deadline) {
	}

	/** Crystals removed on the client whose removal the server has not confirmed yet, by entity id. */
	private static final Int2ObjectMap<Pending> PENDING = new Int2ObjectOpenHashMap<>();
	private static long ticks;
	private static int predictedTarget = -1;
	private static boolean repick;

	private CrystalOptimizer() {
	}

	/**
	 * Right before the attack is sent. Decides here because the client resets the attack strength right after the
	 * attack, while the server still sees the old value.
	 */
	public static void beforeAttack(Player player, Entity target) {
		predictedTarget = -1;
		if (!CpvpConfig.get().crystalOptimizer || !(target instanceof EndCrystal crystal) || crystal.isRemoved()
				|| !(player instanceof LocalPlayer local) || local.isSpectator()) {
			return;
		}
		if (breaks(local, local.getMainHandItem(), local.getAttackStrengthScale(0.5F))) {
			predictedTarget = crystal.getId();
		}
	}

	/** Right after the attack packet was sent: takes the crystal out of the client world. */
	public static void afterAttack(Entity target) {
		boolean predicted = predictedTarget == target.getId();
		predictedTarget = -1;
		if (!predicted || !(target instanceof EndCrystal crystal) || crystal.isRemoved() || !(crystal.level() instanceof ClientLevel level)) {
			return;
		}
		level.removeEntity(crystal.getId(), Entity.RemovalReason.KILLED);
		if (CpvpConfig.get().crystalGhostProtection) {
			PENDING.put(crystal.getId(), new Pending(crystal, level, ticks + timeoutTicks()));
		}
		repick = true;
	}

	/**
	 * Whether the server breaks a crystal with this hit. It does whenever the hit deals any damage (see
	 * {@code Player.attack}): base damage after Strength and Weakness, or the bonus of Sharpness.
	 */
	public static boolean breaks(Player player, ItemStack weapon, float attackStrength) {
		if (attackDamage(player, weapon) > 0.0) {
			return true;
		}
		return attackStrength > 0.0F && sharpness(player, weapon) > 0;
	}

	/** The attack damage the server will use: the base value plus weapon modifiers and Strength / Weakness. */
	public static double attackDamage(Player player, ItemStack weapon) {
		AttributeInstance own = player.getAttribute(Attributes.ATTACK_DAMAGE);
		AttributeInstance damage = new AttributeInstance(Attributes.ATTACK_DAMAGE, instance -> {
		});
		damage.setBaseValue(own != null ? own.getBaseValue() : 1.0);
		BiConsumer<Holder<Attribute>, AttributeModifier> add = (attribute, modifier) -> {
			if (attribute.is(Attributes.ATTACK_DAMAGE)) {
				damage.addOrUpdateTransientModifier(modifier);
			}
		};
		weapon.forEachModifier(EquipmentSlot.MAINHAND, add);
		for (MobEffectInstance effect : player.getActiveEffects()) {
			effect.getEffect().value().createModifiers(effect.getAmplifier(), add);
		}
		return damage.getValue();
	}

	private static int sharpness(Player player, ItemStack weapon) {
		return player.registryAccess().lookupOrThrow(Registries.ENCHANTMENT).get(Enchantments.SHARPNESS)
				.map(holder -> EnchantmentHelper.getItemEnchantmentLevel(holder, weapon))
				.orElse(0);
	}

	/** The server removed these entities: the predictions for them were right. */
	public static void onEntitiesRemoved(IntList ids) {
		if (!PENDING.isEmpty()) {
			ids.forEach(PENDING::remove);
		}
	}

	/** Every client tick: puts crystals back that the server did not break after all. */
	public static void tick(Minecraft mc) {
		if (!mc.isPaused()) {
			ticks++;
		}
		repick = false;
		if (PENDING.isEmpty()) {
			return;
		}
		Iterator<Pending> it = PENDING.values().iterator();
		while (it.hasNext()) {
			Pending pending = it.next();
			if (pending.level() != mc.level) {
				it.remove();
			} else if (ticks >= pending.deadline()) {
				it.remove();
				restore(pending);
			}
		}
	}

	private static void restore(Pending pending) {
		EndCrystal crystal = pending.crystal();
		if (pending.level().getEntity(crystal.getId()) == null) {
			((EntityInvoker) crystal).cpvpessentials$unsetRemoved();
			pending.level().addEntity(crystal);
			CpvpEssentials.LOGGER.debug("End crystal {} was not broken by the server, showing it again", crystal.getId());
		}
	}

	/** True once after a crystal was removed: the crosshair target has to be updated. */
	public static boolean consumeRepick() {
		boolean value = repick;
		repick = false;
		return value;
	}

	public static void reset() {
		PENDING.clear();
		predictedTarget = -1;
		repick = false;
	}

	/** How long to wait for the server: a second plus two round trips, at most five seconds. */
	private static int timeoutTicks() {
		Minecraft mc = Minecraft.getInstance();
		ClientPacketListener connection = mc.getConnection();
		int latency = 0;
		if (connection != null && mc.player != null) {
			PlayerInfo info = connection.getPlayerInfo(mc.player.getUUID());
			if (info != null) {
				latency = Math.max(0, info.getLatency());
			}
		}
		return Math.min(100, 20 + latency * 2 / 50);
	}
}
