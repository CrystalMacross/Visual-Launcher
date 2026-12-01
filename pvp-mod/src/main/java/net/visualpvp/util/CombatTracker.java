package net.visualpvp.util;

import net.minecraft.client.Minecraft;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.phys.EntityHitResult;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;

/** Reach and combo bookkeeping. */
public final class CombatTracker {
	private CombatTracker() {}

	public static double lastReach = -1;
	public static long lastReachTime;
	public static int combo;
	public static long lastComboTime;

	private static int targetId = -1;
	private static int targetHurt;
	/** Client tick counter: hit detection must not depend on frame rate or lag spikes. */
	private static long tick;
	private static long lastAttackTick;
	private static long lastComboTick;
	private static int lastSelfHurt;

	/** Called when the local player attacks an entity. */
	public static void onAttack(Entity target) {
		Minecraft mc = Minecraft.getInstance();
		if (mc.player == null) return;
		Vec3 eye = mc.player.getEyePosition();
		HitResult hit = mc.hitResult;
		double dist;
		if (hit instanceof EntityHitResult ehr && ehr.getEntity() == target) {
			dist = eye.distanceTo(hit.getLocation());
		} else {
			Vec3 closest = clamp(eye, target);
			dist = eye.distanceTo(closest);
		}
		lastReach = dist;
		lastReachTime = System.currentTimeMillis();
		targetId = target.getId();
		targetHurt = target instanceof LivingEntity le ? le.hurtTime : 0;
		lastAttackTick = tick;
	}

	private static Vec3 clamp(Vec3 p, Entity e) {
		var bb = e.getBoundingBox();
		return new Vec3(Math.max(bb.minX, Math.min(bb.maxX, p.x)), Math.max(bb.minY, Math.min(bb.maxY, p.y)), Math.max(bb.minZ, Math.min(bb.maxZ, p.z)));
	}

	public static void tick() {
		tick++;
		Minecraft mc = Minecraft.getInstance();
		if (mc.player == null || mc.level == null) { combo = 0; targetId = -1; return; }
		// A hit "lands" when the entity we just attacked (re)starts its hurt animation.
		if (targetId != -1) {
			Entity e = mc.level.getEntity(targetId);
			if (!(e instanceof LivingEntity le) || tick - lastAttackTick > 20) {
				targetId = -1;
			} else if (le.hurtTime > targetHurt) {
				combo++;
				lastComboTick = tick;
				lastComboTime = System.currentTimeMillis();
				targetId = -1;
			} else {
				targetHurt = le.hurtTime;
			}
		}
		int selfHurt = mc.player.hurtTime;
		if (selfHurt > lastSelfHurt) combo = 0;
		lastSelfHurt = selfHurt;
		if (combo > 0 && tick - lastComboTick > 50) combo = 0;
	}
}
