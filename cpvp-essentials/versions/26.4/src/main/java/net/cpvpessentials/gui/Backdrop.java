package net.cpvpessentials.gui;

import java.util.Random;

import org.joml.Matrix3x2fStack;

import net.minecraft.client.gui.GuiGraphicsExtractor;

/**
 * The animated backdrop behind the menu: drifting aurora light in the colours of the end crystal, slow light
 * beams from the logo corner, and end crystal shards floating upwards (with a little parallax to the mouse).
 * Everything is a handful of textured quads, so it costs nothing next to the game.
 */
final class Backdrop {
	private static final int[] AURORA = { 0x6A2BFF, 0xE24BFF, 0x2EC8FF, 0x8B5CF6 };
	private static final int[] SHARD_COLORS = { 0xE24BFF, 0xA98BFF, 0x39D5FF, 0xF7EDFF };
	private static final int SHARDS = 56;

	private final Shard[] shards = new Shard[SHARDS];
	private final Random random = new Random(0xC9_7A1L);
	private int width = -1;
	private int height = -1;

	private static final class Shard {
		float x;
		float y;
		float depth;
		float size;
		float speed;
		float sway;
		float rot;
		float spin;
		float phase;
		int color;
	}

	private void seed(int width, int height) {
		this.width = width;
		this.height = height;
		for (int i = 0; i < SHARDS; i++) {
			shards[i] = spawn(true);
		}
	}

	private Shard spawn(boolean anywhere) {
		Shard s = new Shard();
		s.depth = 0.3f + random.nextFloat() * 0.7f;
		s.x = random.nextFloat() * width;
		s.y = anywhere ? random.nextFloat() * height : height + 10 + random.nextFloat() * 30;
		s.size = (1.6f + random.nextFloat() * 2.6f) * s.depth;
		s.speed = (5f + random.nextFloat() * 12f) * s.depth;
		s.sway = 2f + random.nextFloat() * 5f;
		s.rot = random.nextFloat() * (float) Math.PI;
		s.spin = (random.nextFloat() - 0.5f) * 1.2f;
		s.phase = random.nextFloat() * (float) Math.PI * 2f;
		s.color = SHARD_COLORS[random.nextInt(SHARD_COLORS.length)];
		return s;
	}

	void render(GuiGraphicsExtractor g, int width, int height, float time, float dt, float alpha, double mouseX, double mouseY) {
		if (width != this.width || height != this.height) {
			seed(width, height);
		}
		float px = (float) ((mouseX - width / 2.0) / Math.max(1, width));
		float py = (float) ((mouseY - height / 2.0) / Math.max(1, height));
		drawAurora(g, width, height, time, alpha, px, py);
		drawBeams(g, width, height, time, alpha);
		drawShards(g, width, height, time, dt, alpha, px, py);
	}

	/** Four large soft lights that wander slowly across the screen. */
	private void drawAurora(GuiGraphicsExtractor g, int width, int height, float time, float alpha, float px, float py) {
		int big = Math.max(width, height);
		for (int i = 0; i < AURORA.length; i++) {
			float t = time * (0.05f + 0.017f * i) + i * 1.7f;
			float cx = width * (0.5f + 0.38f * (float) Math.sin(t * 1.3f + i)) - px * 30f;
			float cy = height * (0.5f + 0.34f * (float) Math.cos(t + i * 2.3f)) - py * 22f;
			float pulse = 0.75f + 0.25f * (float) Math.sin(time * 0.6f + i * 1.9f);
			int size = Math.round(big * (0.62f + 0.12f * (i % 3)));
			Ui.glow(g, Math.round(cx), Math.round(cy), size, Ui.withAlpha(AURORA[i], Math.round(118 * alpha * pulse)));
		}
	}

	/** Three faint beams of light fanning out from the top left, where the crystal logo sits. */
	private void drawBeams(GuiGraphicsExtractor g, int width, int height, float time, float alpha) {
		Matrix3x2fStack pose = g.pose();
		float length = (float) Math.hypot(width, height) * 1.1f;
		for (int i = 0; i < 3; i++) {
			float angle = 0.32f + i * 0.24f + 0.07f * (float) Math.sin(time * 0.23f + i * 2.1f);
			float strength = 0.6f + 0.4f * (float) Math.sin(time * 0.4f + i * 1.3f);
			int a = Math.round(26 * alpha * strength);
			pose.pushMatrix();
			pose.translate(-width * 0.05f, -height * 0.12f);
			pose.rotate(angle);
			for (int layer = 0; layer < 3; layer++) {
				int half = 10 + layer * 16 + i * 6;
				int la = a / (layer + 1);
				Ui.gradientH(g, 0, -half, Math.round(length), half, Ui.withAlpha(0xD9C2FF, la), Ui.withAlpha(0xD9C2FF, 0));
			}
			pose.popMatrix();
		}
	}

	private void drawShards(GuiGraphicsExtractor g, int width, int height, float time, float dt, float alpha, float px, float py) {
		Matrix3x2fStack pose = g.pose();
		for (int i = 0; i < SHARDS; i++) {
			Shard s = shards[i];
			s.y -= s.speed * dt;
			s.x += (float) Math.sin(time * 0.7f + s.phase) * s.sway * dt;
			s.rot += s.spin * dt;
			if (s.y < -20) {
				shards[i] = s = spawn(false);
			}
			float x = s.x - px * 40f * s.depth;
			float y = s.y - py * 30f * s.depth;
			float twinkle = 0.55f + 0.45f * (float) Math.sin(time * 2.2f + s.phase);
			int glowA = Math.round(120 * alpha * twinkle * s.depth);
			Ui.glow(g, Math.round(x), Math.round(y), Math.max(6, Math.round(s.size * 7f)), Ui.withAlpha(s.color, glowA));
			pose.pushMatrix();
			pose.translate(x, y);
			pose.rotate(s.rot);
			int half = Math.max(1, Math.round(s.size / 2f));
			g.fill(-half, -half, half, half, Ui.withAlpha(s.color, Math.round(230 * alpha * (0.5f + 0.5f * twinkle) * s.depth)));
			pose.popMatrix();
		}
	}
}
