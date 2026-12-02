package net.visualpvp.modules.pvp;

import com.mojang.blaze3d.vertex.PoseStack;
import net.fabricmc.fabric.api.client.rendering.v1.RenderStateDataKey;
import net.minecraft.core.Holder;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.ShieldItem;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.setting.ModeSetting;
import net.visualpvp.setting.SliderSetting;
import net.visualpvp.ui.Colors;

import java.util.HashMap;
import java.util.Iterator;
import java.util.Map;

/** First-person shield placement plus shield status colours (ready / blocking / disabled by an axe). */
public class ShieldTweaksModule extends Module {
	private static ShieldTweaksModule instance;

	/** Entity id of the entity whose held items are being rendered (third person). */
	public static final RenderStateDataKey<Integer> HOLDER = RenderStateDataKey.create(() -> "3434 shield holder");

	/** An axe disables a shield for 5 seconds. */
	private static final int DISABLE_TICKS = 100;

	public final SliderSetting offsetX = slider("Offset X", 0, -0.5, 0.5, 0.01);
	public final SliderSetting offsetY = slider("Offset Y", 0, -0.5, 0.5, 0.01);
	public final SliderSetting offsetZ = slider("Offset Z", 0, -0.5, 0.5, 0.01);
	public final SliderSetting scale = slider("Scale", 1, 0.3, 1.5, 0.05, "x");
	public final SliderSetting lower = slider("Lower While Blocking", 0, 0, 0.4, 0.01);
	public final BoolSetting status = bool("Status Colors", true);
	public final ModeSetting appliesTo = mode("Status For", "Everyone", "Everyone", "Only Me", "Only Others");
	public final ColorSetting readyColor = color("Ready Color", 0xFF5CFF8A);
	public final BoolSetting blockTint = bool("Tint While Blocking", false);
	public final ColorSetting blockColor = color("Blocking Color", 0xFF5CB8FF);
	public final ColorSetting disabledColor = color("Disabled Color", 0xFFFF4D4D);
	public final BoolSetting fade = bool("Fade Back To Ready", true);

	private final Map<Integer, Long> disabledUntil = new HashMap<>();
	private static int holder = Integer.MIN_VALUE;

	public ShieldTweaksModule() {
		super("Shield Tweaks", "Move your shield and see when shields are disabled", Category.PVP, false);
		instance = this;
	}

	public static ShieldTweaksModule get() { return instance; }
	public static boolean active() { return instance != null && instance.isEnabled(); }

	public static void setHolder(int id) { holder = id; }
	public static void clearHolder() { holder = Integer.MIN_VALUE; }

	public static boolean isShield(ItemStack s) { return s.getItem() instanceof ShieldItem; }

	/** First-person transform, applied right before the shield model is submitted. */
	public void transform(PoseStack pose, LivingEntity entity) {
		float y = offsetY.f();
		if (entity.isBlocking()) y -= lower.f();
		pose.translate(offsetX.f(), y, offsetZ.f());
		float s = scale.f();
		if (s != 1f) pose.scale(s, s, s);
	}

	/** Tint for the shield model currently being submitted, or the original value. */
	public static int tint(int original) {
		ShieldTweaksModule m = instance;
		if (m == null || !m.isEnabled() || !m.status.on() || holder == Integer.MIN_VALUE || mc.level == null) return original;
		Entity e = mc.level.getEntity(holder);
		if (!(e instanceof LivingEntity le)) return original;
		boolean self = le == mc.player;
		if (self && m.appliesTo.is("Only Others") || !self && m.appliesTo.is("Only Me")) return original;
		float disabled = m.disabledFraction(le);
		int ready = m.readyColor.color();
		if (disabled > 0f) {
			int off = m.disabledColor.color();
			return 0xFF000000 | (m.fade.on() ? Colors.lerp(ready, off, disabled) : off) & 0xFFFFFF;
		}
		if (m.blockTint.on() && le.isBlocking()) return 0xFF000000 | (m.blockColor.color() & 0xFFFFFF);
		return 0xFF000000 | (ready & 0xFFFFFF);
	}

	/** 1 right after the shield was disabled, falling to 0 once it can block again. */
	public float disabledFraction(LivingEntity e) {
		if (e instanceof Player p && p == mc.player) {
			ItemStack shield = ownShield();
			if (shield.isEmpty()) return 0f;
			return p.getCooldowns().getCooldownPercent(shield, mc.getDeltaTracker().getGameTimeDeltaPartialTick(false));
		}
		Long until = disabledUntil.get(e.getId());
		if (until == null || mc.level == null) return 0f;
		float left = until - mc.level.getGameTime() - mc.getDeltaTracker().getGameTimeDeltaPartialTick(false);
		return Math.max(0f, Math.min(1f, left / DISABLE_TICKS));
	}

	private static ItemStack ownShield() {
		if (mc.player == null) return ItemStack.EMPTY;
		for (InteractionHand h : InteractionHand.values()) {
			ItemStack s = mc.player.getItemInHand(h);
			if (isShield(s)) return s;
		}
		return ItemStack.EMPTY;
	}

	/** A shield-break sound from the server: the nearest other player holding a shield just got disabled. */
	public static void onSound(Holder<SoundEvent> sound, double x, double y, double z) {
		ShieldTweaksModule m = instance;
		if (m == null || !m.isEnabled() || mc.level == null || mc.player == null) return;
		if (!sound.is(SoundEvents.SHIELD_BREAK.key())) return;
		Player best = null;
		double bestD = 9.0;
		for (Player p : mc.level.players()) {
			if (p == mc.player || !(isShield(p.getMainHandItem()) || isShield(p.getOffhandItem()))) continue;
			double d = p.distanceToSqr(x, y, z);
			if (d < bestD) { bestD = d; best = p; }
		}
		if (best != null) m.disabledUntil.put(best.getId(), mc.level.getGameTime() + DISABLE_TICKS);
	}

	@Override
	public void onTick() {
		if (mc.level == null) { disabledUntil.clear(); return; }
		long now = mc.level.getGameTime();
		for (Iterator<Map.Entry<Integer, Long>> it = disabledUntil.entrySet().iterator(); it.hasNext(); ) {
			Map.Entry<Integer, Long> en = it.next();
			if (en.getValue() <= now || mc.level.getEntity(en.getKey()) == null) it.remove();
		}
	}

	@Override
	protected void onDisable() { disabledUntil.clear(); }
}
