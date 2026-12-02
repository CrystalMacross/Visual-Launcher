package net.visualpvp.modules.visual;

import com.mojang.blaze3d.vertex.PoseStack;
import com.mojang.blaze3d.vertex.VertexConsumer;
import net.fabricmc.fabric.api.client.rendering.v1.world.WorldRenderContext;
import net.minecraft.client.renderer.rendertype.RenderTypes;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.phys.Vec3;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.setting.ModeSetting;
import net.visualpvp.setting.SliderSetting;

import java.awt.Color;
import java.util.*;

/** A glowing beam that follows the feet of other players (and optionally mobs). */
public class TrailModule extends Module {
	private final ModeSetting targets = mode("Targets", "Players", "Players", "Players & Mobs");
	private final BoolSetting self = bool("Own Trail", false);
	private final SliderSetting height = slider("Beam Height", 0.5, 0.05, 1.5, 0.05);
	private final SliderSetting width = slider("Ground Width", 0.3, 0.0, 1.0, 0.05);
	private final ColorSetting color = color("Color", 0xFF39FF7A);
	private final BoolSetting rainbow = bool("Rainbow Along Trail", false);
	private final SliderSetting brightness = slider("Brightness", 100, 10, 100, 5, "%");

	/** The trail always fades out over this many ticks. */
	private static final int FADE_TICKS = 5;

	private record Point(Vec3 pos, long tick) {}

	private final Map<Integer, ArrayDeque<Point>> trails = new HashMap<>();
	private long tick;

	public TrailModule() { super("Trail", "Glowing beam behind your opponents' feet", Category.VISUAL, false); }

	private boolean tracked(Entity e) {
		if (e == mc.player) return self.on();
		if (e.isInvisible() || !e.isAlive()) return false;
		if (e instanceof Player) return true;
		return targets.is("Players & Mobs") && e instanceof LivingEntity;
	}

	@Override
	public void onTick() {
		if (mc.level == null || mc.player == null) { trails.clear(); return; }
		tick++;
		Set<Integer> seen = new HashSet<>();
		for (Entity e : mc.level.entitiesForRendering()) {
			if (!tracked(e) || e.distanceToSqr(mc.player) > 96 * 96) continue;
			seen.add(e.getId());
			ArrayDeque<Point> q = trails.computeIfAbsent(e.getId(), k -> new ArrayDeque<>());
			q.addLast(new Point(e.position(), tick));
			while (!q.isEmpty() && tick - q.peekFirst().tick() > FADE_TICKS) q.pollFirst();
		}
		trails.keySet().retainAll(seen);
	}

	@Override
	protected void onDisable() { trails.clear(); }

	/** Called after entities are rendered. */
	public void render(WorldRenderContext ctx) {
		if (!isEnabled() || mc.level == null || trails.isEmpty()) return;
		Vec3 cam = mc.gameRenderer.getMainCamera().position();
		float partial = mc.getDeltaTracker().getGameTimeDeltaPartialTick(false);
		PoseStack pose = ctx.matrices();
		VertexConsumer vc = ctx.consumers().getBuffer(RenderTypes.lightning());
		PoseStack.Pose last = pose.last();
		float h = height.f(), w = width.f() / 2f;
		float bright = brightness.f() / 100f;
		float now = tick + partial;
		for (Map.Entry<Integer, ArrayDeque<Point>> en : trails.entrySet()) {
			Entity e = mc.level.getEntity(en.getKey());
			if (e == null) continue;
			List<Vec3> pts = new ArrayList<>();
			List<Float> life = new ArrayList<>();
			for (Point pt : en.getValue()) {
				float age = now - pt.tick();
				if (age >= FADE_TICKS) continue;
				pts.add(pt.pos());
				life.add(1f - age / FADE_TICKS);
			}
			pts.add(e.getPosition(partial));
			life.add(1f);
			int n = pts.size();
			if (n < 2) continue;
			for (int i = 0; i < n - 1; i++) {
				Vec3 a = pts.get(i).subtract(cam), b = pts.get(i + 1).subtract(cam);
				if (a.distanceToSqr(b) < 1.0e-6) continue;
				float fa = life.get(i), fb = life.get(i + 1);
				int ca = colorAt(fa, i), cb = colorAt(fb, i + 1);
				float aa = fa * bright, ab = fb * bright;
				// vertical beam
				quad(vc, last, a.x, a.y, a.z, b.x, b.y, b.z, 0, h, ca, aa, cb, ab);
				// flat glow on the ground
				if (w > 0) ground(vc, last, a, b, w, ca, aa * 0.8f, cb, ab * 0.8f);
			}
		}
	}

	private int colorAt(float t, int index) {
		if (!rainbow.on() && !color.chroma) return color.get();
		float hue = (System.currentTimeMillis() % 4000L) / 4000f + index * 0.025f;
		return 0xFF000000 | (Color.HSBtoRGB(hue % 1f, 0.75f, 1f) & 0xFFFFFF);
	}

	private static void vertex(VertexConsumer vc, PoseStack.Pose pose, double x, double y, double z, int c, float alpha) {
		// lightning blends additively: colour times alpha is the brightness
		int r = Math.round(((c >> 16) & 0xFF) * alpha), g = Math.round(((c >> 8) & 0xFF) * alpha), b = Math.round((c & 0xFF) * alpha);
		vc.addVertex(pose, (float) x, (float) y, (float) z).setColor(r, g, b, Math.round(255 * alpha));
	}

	private static void quad(VertexConsumer vc, PoseStack.Pose pose, double ax, double ay, double az, double bx, double by, double bz,
		float y0, float y1, int ca, float aa, int cb, float ab) {
		vertex(vc, pose, ax, ay + y0, az, ca, aa);
		vertex(vc, pose, ax, ay + y1, az, ca, aa * 0.3f);
		vertex(vc, pose, bx, by + y1, bz, cb, ab * 0.3f);
		vertex(vc, pose, bx, by + y0, bz, cb, ab);
		// back side, so the beam is visible from both directions
		vertex(vc, pose, bx, by + y0, bz, cb, ab);
		vertex(vc, pose, bx, by + y1, bz, cb, ab * 0.3f);
		vertex(vc, pose, ax, ay + y1, az, ca, aa * 0.3f);
		vertex(vc, pose, ax, ay + y0, az, ca, aa);
	}

	private static void ground(VertexConsumer vc, PoseStack.Pose pose, Vec3 a, Vec3 b, float w, int ca, float aa, int cb, float ab) {
		Vec3 dir = b.subtract(a);
		Vec3 side = new Vec3(-dir.z, 0, dir.x).normalize().scale(w);
		double y = 0.02;
		vertex(vc, pose, a.x - side.x, a.y + y, a.z - side.z, ca, 0);
		vertex(vc, pose, a.x, a.y + y, a.z, ca, aa);
		vertex(vc, pose, b.x, b.y + y, b.z, cb, ab);
		vertex(vc, pose, b.x - side.x, b.y + y, b.z - side.z, cb, 0);
		vertex(vc, pose, a.x, a.y + y, a.z, ca, aa);
		vertex(vc, pose, a.x + side.x, a.y + y, a.z + side.z, ca, 0);
		vertex(vc, pose, b.x + side.x, b.y + y, b.z + side.z, cb, 0);
		vertex(vc, pose, b.x, b.y + y, b.z, cb, ab);
		// and the undersides
		vertex(vc, pose, b.x - side.x, b.y + y, b.z - side.z, cb, 0);
		vertex(vc, pose, b.x, b.y + y, b.z, cb, ab);
		vertex(vc, pose, a.x, a.y + y, a.z, ca, aa);
		vertex(vc, pose, a.x - side.x, a.y + y, a.z - side.z, ca, 0);
		vertex(vc, pose, b.x, b.y + y, b.z, cb, ab);
		vertex(vc, pose, b.x + side.x, b.y + y, b.z + side.z, cb, 0);
		vertex(vc, pose, a.x + side.x, a.y + y, a.z + side.z, ca, 0);
		vertex(vc, pose, a.x, a.y + y, a.z, ca, aa);
	}
}
