package net.visualpvp.modules.visual;

import com.mojang.blaze3d.vertex.PoseStack;
import com.mojang.blaze3d.vertex.VertexConsumer;
import net.minecraft.client.renderer.SubmitNodeCollector;
import net.minecraft.client.renderer.rendertype.RenderTypes;
import net.minecraft.tags.ItemTags;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.setting.ModeSetting;
import net.visualpvp.setting.SliderSetting;
import net.visualpvp.ui.Colors;
import org.joml.Matrix4f;
import org.joml.Quaternionf;
import org.joml.Vector3f;

/**
 * Glowing effects around the item in your hand (first person): waves, ripples,
 * aura, orbiting orbs, helix, flames, sparkles, rings, lightning and a vortex.
 * Everything is additive light, so it reads as glow on any background.
 */
public class VfxModule extends Module {
	public static final String[] EFFECTS = {"Waves", "Ripples", "Aura", "Orbit", "Helix", "Flames", "Sparkles", "Rings", "Lightning", "Vortex"};

	public final ModeSetting effect = mode("Effect", "Waves", EFFECTS);
	public final ColorSetting color = color("Color", 0xFF39FF7A);
	public final BoolSetting gradient = bool("Gradient", true);
	public final ColorSetting color2 = color("Second Color", 0xFF2EC5FF);
	public final SliderSetting speed = slider("Speed", 1, 0.2, 3, 0.1, "x");
	public final SliderSetting size = slider("Size", 1, 0.5, 2, 0.05, "x");
	public final SliderSetting intensity = slider("Intensity", 80, 10, 100, 5, "%");
	public final ModeSetting hand = mode("Hand", "Main Hand", "Main Hand", "Off Hand", "Both");
	public final BoolSetting weaponsOnly = bool("Weapons Only", false);

	private static VfxModule instance;

	public VfxModule() {
		super("VFX", "Glowing effects on the item in your hand", Category.VISUAL, false);
		instance = this;
	}

	public static VfxModule get() { return instance; }

	private boolean applies(ItemStack stack, boolean mainHand) {
		if (stack.isEmpty()) return false;
		if (hand.is("Main Hand") && !mainHand || hand.is("Off Hand") && mainHand) return false;
		if (!weaponsOnly.on()) return true;
		return stack.is(ItemTags.SWORDS) || stack.is(ItemTags.AXES) || stack.is(Items.MACE) || stack.is(Items.TRIDENT)
			|| stack.is(ItemTags.SPEARS);
	}

	/** Called right before a first-person item is submitted; the pose is the hand's space. */
	public static void submit(PoseStack pose, SubmitNodeCollector collector, LivingEntity entity, ItemStack stack, boolean mainHand, boolean rightSide) {
		VfxModule m = instance;
		if (m == null || !m.isEnabled() || !m.applies(stack, mainHand)) return;
		float t = (System.nanoTime() / 1_000_000_000f % 3600f) * m.speed.f();
		float side = rightSide ? 1f : -1f;
		pose.pushPose();
		// the held item's own space (vanilla first-person display transform for handheld items),
		// turned so +Y runs along the blade from the grip to the tip
		pose.translate(side * 1.13f / 16f, 3.2f / 16f, 1.13f / 16f);
		pose.mulPose(new Quaternionf().rotationXYZ(0f, (float) Math.toRadians(-90 * side), (float) Math.toRadians(25 * side)));
		pose.scale(0.68f, 0.68f, 0.68f);
		pose.mulPose(new Quaternionf().rotationZ((float) Math.toRadians(-45)));
		float s = m.size.f() * 1.25f;
		pose.scale(s, s, s);
		String fx = m.effect.get();
		collector.submitCustomGeometry(pose, RenderTypes.lightning(), (p, vc) -> new Painter(m, p.pose(), vc, t, side).draw(fx));
		pose.popPose();
	}

	/** Builds the geometry of one effect. */
	private static final class Painter {
		private final VfxModule m;
		private final Matrix4f mat;
		private final VertexConsumer vc;
		private final float t, side, alpha;
		private final int c1, c2;
		private final Vector3f tmp = new Vector3f();

		Painter(VfxModule m, Matrix4f mat, VertexConsumer vc, float t, float side) {
			this.m = m; this.mat = mat; this.vc = vc; this.t = t; this.side = side;
			this.alpha = m.intensity.f() / 100f;
			this.c1 = m.color.color();
			this.c2 = m.gradient.on() ? m.color2.color() : c1;
		}

		void draw(String fx) {
			switch (fx) {
				case "Ripples" -> ripples();
				case "Aura" -> aura();
				case "Orbit" -> orbit();
				case "Helix" -> helix();
				case "Flames" -> flames();
				case "Sparkles" -> sparkles();
				case "Rings" -> rings();
				case "Lightning" -> lightning();
				case "Vortex" -> vortex();
				default -> waves();
			}
		}

		// ---- primitives ----

		private int col(float k) { return Colors.lerp(c1, c2, Math.max(0f, Math.min(1f, k))); }

		private void v(float x, float y, float z, int c, float a) {
			a = Math.max(0f, Math.min(1f, a * alpha));
			mat.transformPosition(x, y, z, tmp);
			int r = Math.round(((c >> 16) & 0xFF) * a), g = Math.round(((c >> 8) & 0xFF) * a), b = Math.round((c & 0xFF) * a);
			vc.addVertex(tmp.x, tmp.y, tmp.z).setColor(r, g, b, Math.round(255 * a));
		}

		/** Double-sided quad. */
		private void quad(float[] a, float[] b, float[] c, float[] d, int ca, float aa, int cb, float ab, int cc, float ac, int cd, float ad) {
			v(a[0], a[1], a[2], ca, aa); v(b[0], b[1], b[2], cb, ab); v(c[0], c[1], c[2], cc, ac); v(d[0], d[1], d[2], cd, ad);
			v(d[0], d[1], d[2], cd, ad); v(c[0], c[1], c[2], cc, ac); v(b[0], b[1], b[2], cb, ab); v(a[0], a[1], a[2], ca, aa);
		}

		/** A soft glowing point: two crossed quads that fade to the edges. */
		private void orb(float x, float y, float z, float r, int c, float a) {
			float[] o = {x, y, z};
			quad(new float[]{x - r, y, z}, o, new float[]{x, y + r, z}, new float[]{x - r, y + r, z}, c, 0, c, a, c, 0, c, 0);
			quad(o, new float[]{x + r, y, z}, new float[]{x + r, y + r, z}, new float[]{x, y + r, z}, c, a, c, 0, c, 0, c, 0);
			quad(new float[]{x - r, y - r, z}, new float[]{x, y - r, z}, o, new float[]{x - r, y, z}, c, 0, c, 0, c, a, c, 0);
			quad(new float[]{x, y - r, z}, new float[]{x + r, y - r, z}, new float[]{x + r, y, z}, o, c, 0, c, 0, c, 0, c, a);
			// and the same across the other axis, so it stays visible when the hand turns
			quad(new float[]{x, y, z - r}, o, new float[]{x, y + r, z}, new float[]{x, y + r, z - r}, c, 0, c, a, c, 0, c, 0);
			quad(o, new float[]{x, y, z + r}, new float[]{x, y + r, z + r}, new float[]{x, y + r, z}, c, a, c, 0, c, 0, c, 0);
			quad(new float[]{x, y - r, z - r}, new float[]{x, y - r, z}, o, new float[]{x, y, z - r}, c, 0, c, 0, c, a, c, 0);
			quad(new float[]{x, y - r, z}, new float[]{x, y - r, z + r}, new float[]{x, y, z + r}, o, c, 0, c, 0, c, 0, c, a);
		}

		/** Thin glowing segment between two points, as a ribbon facing roughly toward the viewer. */
		private void line(float x0, float y0, float z0, float x1, float y1, float z1, float w, int ca, float aa, int cb, float ab) {
			float dx = x1 - x0, dy = y1 - y0;
			float len = (float) Math.sqrt(dx * dx + dy * dy);
			float nx = len < 1e-5f ? w : -dy / len * w, ny = len < 1e-5f ? 0 : dx / len * w;
			quad(new float[]{x0 - nx, y0 - ny, z0}, new float[]{x1 - nx, y1 - ny, z1}, new float[]{x1, y1, z1}, new float[]{x0, y0, z0}, ca, 0, cb, 0, cb, ab, ca, aa);
			quad(new float[]{x0, y0, z0}, new float[]{x1, y1, z1}, new float[]{x1 + nx, y1 + ny, z1}, new float[]{x0 + nx, y0 + ny, z0}, ca, aa, cb, ab, cb, 0, ca, 0);
		}

		/** Ring in the plane given by the two axes (u, v), drawn as a soft band. */
		private void ring(float cx, float cy, float cz, float r, float w, float ux, float uy, float uz, float vx, float vy, float vz, float a, float hueShift) {
			int n = 40;
			for (int i = 0; i < n; i++) {
				float a0 = (float) (i * Math.PI * 2 / n), a1 = (float) ((i + 1) * Math.PI * 2 / n);
				float c0 = (float) Math.cos(a0), s0 = (float) Math.sin(a0), c1 = (float) Math.cos(a1), s1 = (float) Math.sin(a1);
				int ca = col((float) Math.abs(Math.sin(a0 / 2 + hueShift))), cb = col((float) Math.abs(Math.sin(a1 / 2 + hueShift)));
				float[] in0 = {cx + (ux * c0 + vx * s0) * (r - w), cy + (uy * c0 + vy * s0) * (r - w), cz + (uz * c0 + vz * s0) * (r - w)};
				float[] in1 = {cx + (ux * c1 + vx * s1) * (r - w), cy + (uy * c1 + vy * s1) * (r - w), cz + (uz * c1 + vz * s1) * (r - w)};
				float[] mid0 = {cx + (ux * c0 + vx * s0) * r, cy + (uy * c0 + vy * s0) * r, cz + (uz * c0 + vz * s0) * r};
				float[] mid1 = {cx + (ux * c1 + vx * s1) * r, cy + (uy * c1 + vy * s1) * r, cz + (uz * c1 + vz * s1) * r};
				float[] out0 = {cx + (ux * c0 + vx * s0) * (r + w), cy + (uy * c0 + vy * s0) * (r + w), cz + (uz * c0 + vz * s0) * (r + w)};
				float[] out1 = {cx + (ux * c1 + vx * s1) * (r + w), cy + (uy * c1 + vy * s1) * (r + w), cz + (uz * c1 + vz * s1) * (r + w)};
				quad(in0, in1, mid1, mid0, ca, 0, cb, 0, cb, a, ca, a);
				quad(mid0, mid1, out1, out0, ca, a, cb, a, cb, 0, ca, 0);
			}
		}

		private static float hash(int i) {
			int h = i * 0x27d4eb2d;
			h ^= h >>> 15; h *= 0x85ebca6b; h ^= h >>> 13;
			return (h & 0xFFFFFF) / (float) 0x1000000;
		}

		// ---- effects ----

		/** Flowing sine-wave ribbons wrapping around the item. */
		private void waves() {
			int strands = 3, seg = 36;
			for (int k = 0; k < strands; k++) {
				float phase = k * (float) (Math.PI * 2 / strands);
				for (int i = 0; i < seg; i++) {
					float u0 = i / (float) seg, u1 = (i + 1) / (float) seg;
					float y0 = -0.35f + u0 * 0.75f, y1 = -0.35f + u1 * 0.75f;
					float a0 = u0 * 9f - t * 3f + phase, a1 = u1 * 9f - t * 3f + phase;
					float r0 = 0.22f + 0.04f * (float) Math.sin(u0 * 12 + t * 4), r1 = 0.22f + 0.04f * (float) Math.sin(u1 * 12 + t * 4);
					float fade0 = (float) Math.sin(u0 * Math.PI), fade1 = (float) Math.sin(u1 * Math.PI);
					line((float) Math.cos(a0) * r0, y0, (float) Math.sin(a0) * r0, (float) Math.cos(a1) * r1, y1, (float) Math.sin(a1) * r1,
						0.022f, col(u0), fade0, col(u1), fade1);
				}
			}
		}

		/** Rings that grow out of the item and fade, like ripples on water. */
		private void ripples() {
			int n = 4;
			for (int k = 0; k < n; k++) {
				float life = ((t * 0.6f + k / (float) n) % 1f);
				float r = 0.05f + life * 0.42f;
				float a = (1f - life) * (life < 0.1f ? life * 10 : 1f);
				ring(0, 0, 0, r, 0.025f + 0.02f * (1 - life), 1, 0, 0, 0, 1, 0, a, life * 3);
				ring(0, 0, 0, r * 0.9f, 0.02f, 1, 0, 0, 0, 0, 1, a * 0.6f, life * 3 + 1);
			}
		}

		/** Pulsing soft glow around the item. */
		private void aura() {
			float pulse = 0.8f + 0.2f * (float) Math.sin(t * 3);
			int n = 32;
			float r = 0.42f * pulse;
			for (int plane = 0; plane < 2; plane++) {
				for (int i = 0; i < n; i++) {
					float a0 = (float) (i * Math.PI * 2 / n), a1 = (float) ((i + 1) * Math.PI * 2 / n);
					float wob0 = 1f + 0.12f * (float) Math.sin(a0 * 5 + t * 4), wob1 = 1f + 0.12f * (float) Math.sin(a1 * 5 + t * 4);
					float x0 = (float) Math.cos(a0) * r * wob0, y0 = (float) Math.sin(a0) * r * wob0;
					float x1 = (float) Math.cos(a1) * r * wob1, y1 = (float) Math.sin(a1) * r * wob1;
					int cc = col(0), ce0 = col((float) i / n), ce1 = col((float) (i + 1) / n);
					float[] o = {0, 0, 0};
					float[] p0 = plane == 0 ? new float[]{x0, y0, 0} : new float[]{0, y0, x0};
					float[] p1 = plane == 0 ? new float[]{x1, y1, 0} : new float[]{0, y1, x1};
					quad(o, o, p1, p0, cc, 0.9f, cc, 0.9f, ce1, 0, ce0, 0);
				}
			}
		}

		/** Glowing orbs circling the item, with short tails. */
		private void orbit() {
			int n = 3;
			for (int k = 0; k < n; k++) {
				for (int tail = 0; tail < 7; tail++) {
					float a = t * 2.4f + k * (float) (Math.PI * 2 / n) - tail * 0.12f;
					float tilt = (float) Math.sin(a * 0.5f + k) * 0.12f;
					float x = (float) Math.cos(a) * 0.3f, z = (float) Math.sin(a) * 0.3f;
					float fall = 1f - tail / 7f;
					orb(x, tilt + (k - 1) * 0.12f, z, 0.06f * fall + 0.015f, col(k / (float) (n - 1)), fall);
				}
			}
		}

		/** Two strands spiralling up along the item. */
		private void helix() {
			int seg = 40;
			for (int k = 0; k < 2; k++) {
				float phase = k * (float) Math.PI;
				for (int i = 0; i < seg; i++) {
					float u0 = i / (float) seg, u1 = (i + 1) / (float) seg;
					float a0 = u0 * 14f + t * 4f + phase, a1 = u1 * 14f + t * 4f + phase;
					float y0 = -0.38f + u0 * 0.8f, y1 = -0.38f + u1 * 0.8f;
					float r = 0.16f;
					float f0 = (float) Math.sin(u0 * Math.PI), f1 = (float) Math.sin(u1 * Math.PI);
					line((float) Math.cos(a0) * r, y0, (float) Math.sin(a0) * r, (float) Math.cos(a1) * r, y1, (float) Math.sin(a1) * r,
						0.02f, col(k), f0, col(k), f1);
				}
				for (int i = 0; i < 8; i++) {
					float u = (i + (t * 0.8f % 1f)) / 8f;
					float a = u * 14f + t * 4f + phase;
					orb((float) Math.cos(a) * 0.16f, -0.38f + u * 0.8f, (float) Math.sin(a) * 0.16f, 0.035f, col(k), (float) Math.sin(u * Math.PI));
				}
			}
		}

		/** Flickering tongues of fire rising from the item. */
		private void flames() {
			int n = 14;
			for (int i = 0; i < n; i++) {
				float seed = hash(i * 7 + 1);
				float life = (t * (0.9f + seed * 0.6f) + seed) % 1f;
				float x = (hash(i * 13 + 3) - 0.5f) * 0.34f, z = (hash(i * 5 + 11) - 0.5f) * 0.34f;
				float y = -0.45f + (hash(i * 3 + 9) * 0.5f) + life * 0.45f;
				float sway = (float) Math.sin(t * 6 + i) * 0.04f * life;
				float h = 0.26f * (1 - life) + 0.07f, w = 0.085f * (1 - life * 0.7f);
				float a = (life < 0.15f ? life / 0.15f : 1f) * (1 - life);
				int base = col(life), tip = col(1f);
				float cx = x + sway;
				quad(new float[]{cx - w, y, z}, new float[]{cx + w, y, z}, new float[]{cx, y + h, z}, new float[]{cx, y + h, z}, base, a, base, a, tip, 0, tip, 0);
				quad(new float[]{cx, y, z - w}, new float[]{cx, y, z + w}, new float[]{cx, y + h, z}, new float[]{cx, y + h, z}, base, a, base, a, tip, 0, tip, 0);
				orb(cx, y + h * 0.3f, z, w * 1.5f, base, a * 0.8f);
			}
		}

		/** Four-pointed stars popping up around the item. */
		private void sparkles() {
			int n = 16;
			for (int i = 0; i < n; i++) {
				float seed = hash(i * 31 + 7);
				float cycle = t * (0.7f + seed * 0.8f) + seed * 5f;
				int gen = (int) Math.floor(cycle);
				float life = cycle - gen;
				float x = (hash(i * 97 + gen * 13) - 0.5f) * 0.7f;
				float y = (hash(i * 53 + gen * 29) - 0.5f) * 0.8f;
				float z = (hash(i * 17 + gen * 41) - 0.5f) * 0.5f;
				float a = (float) Math.sin(life * Math.PI);
				float r = 0.11f * a + 0.015f;
				int c = col(hash(i + gen));
				line(x - r, y, z, x + r, y, z, 0.022f, c, a, c, a);
				line(x, y - r, z, x, y + r, z, 0.022f, c, a, c, a);
				orb(x, y, z, r * 0.7f, c, a);
			}
		}

		/** Two tilted rings spinning around the item like a gyroscope. */
		private void rings() {
			for (int k = 0; k < 3; k++) {
				float a = t * (1.6f + k * 0.5f) + k * 2f;
				float tilt = 0.6f + k * 0.5f;
				float ca = (float) Math.cos(a), sa = (float) Math.sin(a), ct = (float) Math.cos(tilt), st = (float) Math.sin(tilt);
				// u: spinning direction in XZ, v: tilted up axis
				ring(0, 0, 0, 0.3f + k * 0.04f, 0.02f, ca, 0, sa, -sa * st, ct, ca * st, 0.9f, a);
			}
		}

		/** Crackling electric arcs jumping around the item. */
		private void lightning() {
			int frame = (int) (t * 14f);
			for (int k = 0; k < 4; k++) {
				float seed = hash(frame * 7 + k * 101);
				if (seed < 0.25f) continue;
				float ang = hash(frame * 3 + k * 17) * (float) Math.PI * 2;
				float px = 0, py = -0.3f + hash(frame + k * 5) * 0.2f, pz = 0;
				int steps = 7;
				for (int i = 0; i < steps; i++) {
					float u = (i + 1) / (float) steps;
					float nx = (float) Math.cos(ang) * 0.38f * u + (hash(frame * 11 + k * 7 + i) - 0.5f) * 0.12f;
					float ny = -0.3f + u * 0.7f + (hash(frame * 13 + k * 3 + i) - 0.5f) * 0.1f;
					float nz = (float) Math.sin(ang) * 0.38f * u + (hash(frame * 17 + k * 9 + i) - 0.5f) * 0.12f;
					float a = 1f - u * 0.6f;
					line(px, py, pz, nx, ny, nz, 0.018f, col(u), a, col(u), a);
					line(px, py, pz, nx, ny, nz, 0.05f, col(u), a * 0.25f, col(u), a * 0.25f);
					px = nx; py = ny; pz = nz;
				}
			}
			orb(0, 0, 0, 0.18f, col(0), 0.35f + 0.25f * hash(frame));
		}

		/** Particles spiralling into the item. */
		private void vortex() {
			int n = 24;
			for (int i = 0; i < n; i++) {
				float seed = hash(i * 19 + 3);
				float life = (t * 0.5f + seed) % 1f;
				float r = 0.45f * (1f - life) + 0.03f;
				float a = seed * 6.28f + life * 9f;
				float y = (hash(i * 7) - 0.5f) * 0.5f * (1f - life);
				float x = (float) Math.cos(a) * r, z = (float) Math.sin(a) * r;
				float pa = a - 0.5f, pr = r + 0.06f;
				float al = (float) Math.sin(life * Math.PI);
				line((float) Math.cos(pa) * pr, y, (float) Math.sin(pa) * pr, x, y, z, 0.014f, col(life), 0, col(life), al);
				orb(x, y, z, 0.03f, col(life), al);
			}
		}
	}
}
