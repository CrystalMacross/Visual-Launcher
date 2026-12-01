package net.visualpvp.modules.pvp;

import net.minecraft.client.CameraType;
import net.minecraft.client.renderer.culling.Frustum;
import net.minecraft.gizmos.GizmoStyle;
import net.minecraft.gizmos.Gizmos;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.boss.enderdragon.EndCrystal;
import net.minecraft.world.entity.monster.Enemy;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.setting.SliderSetting;
import net.visualpvp.ui.Colors;
import net.visualpvp.ui.Draw;

import java.util.HashMap;
import java.util.Map;

/**
 * Draws entity hitboxes with custom colours. The box changes colour while the entity is inside
 * your attack reach (same check vanilla uses). Purely visual: hitboxes are not enlarged.
 */
public class HitboxModule extends Module {
	private final BoolSetting players = bool("Players", true);
	private final BoolSetting hostile = bool("Hostile Mobs", true);
	private final BoolSetting passive = bool("Passive Mobs", false);
	private final BoolSetting crystals = bool("End Crystals", true);
	private final BoolSetting others = bool("Other Entities", false);
	private final BoolSetting self = bool("Own Hitbox (3rd Person)", false);

	private final ColorSetting color = color("Hitbox Color", 0xFFFFFFFF);
	private final BoolSetting rangeColor = bool("Color When In Reach", true);
	private final ColorSetting inRange = color("In Reach Color", 0xFF3DD68C).visibleWhen(rangeColor::on);
	private final SliderSetting width = slider("Line Width", 2.0, 1.0, 5.0, 0.5);
	private final BoolSetting fill = bool("Fill", false);
	private final SliderSetting fillOpacity = slider("Fill Opacity", 15, 5, 60, 5, "%").visibleWhen(fill::on);
	private final BoolSetting eyeLine = bool("Eye Height Line", false);
	private final BoolSetting lookLine = bool("Look Direction", false);

	/** Per-entity 0..1 blend towards the in-reach colour, for a smooth transition. */
	private final Map<Integer, Float> blend = new HashMap<>();
	private long lastFrame = System.nanoTime();

	public HitboxModule() { super("Hitboxes", "Colored hitboxes that light up when in reach", Category.PVP, false); }

	private boolean wanted(Entity e) {
		if (e == mc.getCameraEntity()) return self.on() && mc.options.getCameraType() != CameraType.FIRST_PERSON;
		if (e.isInvisible()) return false;
		if (e instanceof Player) return players.on();
		if (e instanceof Enemy) return hostile.on();
		if (e instanceof LivingEntity) return passive.on();
		if (e instanceof EndCrystal) return crystals.on();
		return others.on();
	}

	/** Called while the world collects its debug gizmos for this frame. */
	public void emit(Frustum frustum, float partialTick) {
		if (mc.level == null || mc.player == null) return;
		long now = System.nanoTime();
		float dt = Math.min(0.1f, (now - lastFrame) / 1e9f);
		lastFrame = now;
		float stroke = width.f();

		for (Entity e : mc.level.entitiesForRendering()) {
			if (!wanted(e)) continue;
			Vec3 offset = e.getPosition(partialTick).subtract(e.position());
			AABB box = e.getBoundingBox().move(offset);
			if (!frustum.isVisible(box)) continue;

			boolean reach = rangeColor.on() && e != mc.player && mc.player.isWithinEntityInteractionRange(e, 0);
			float t = Draw.approach(blend.getOrDefault(e.getId(), reach ? 1f : 0f), reach ? 1f : 0f, 18f, dt);
			blend.put(e.getId(), t);
			int c = Colors.lerp(color.color(), inRange.color(), t) | 0xFF000000;

			GizmoStyle style = fill.on()
				? GizmoStyle.strokeAndFill(c, stroke, Colors.withAlpha(c, Math.round(fillOpacity.f() * 2.55f)))
				: GizmoStyle.stroke(c, stroke);
			Gizmos.cuboid(box, style);
			if (eyeLine.on() && e instanceof LivingEntity) {
				double y = box.minY + e.getEyeHeight();
				Gizmos.cuboid(new AABB(box.minX, y - 0.01, box.minZ, box.maxX, y + 0.01, box.maxZ), GizmoStyle.stroke(0xFFF2555A, stroke));
			}
			if (lookLine.on()) {
				Vec3 eye = e.getPosition(partialTick).add(0, e.getEyeHeight(), 0);
				Gizmos.arrow(eye, eye.add(e.getViewVector(partialTick).scale(2.0)), 0xFF4C8DF6, stroke);
			}
		}
		if (blend.size() > 512) blend.clear();
	}
}
