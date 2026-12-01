package net.visualpvp.ui;

import java.util.HashMap;
import java.util.Map;

/** Keyed, frame-rate independent animation values (0..1 or any float). */
public final class Anim {
	private final Map<Object, Float> values = new HashMap<>();
	private float dt;

	void frame(float dt) { this.dt = dt; }

	/** Animate towards 1 when {@code on}, otherwise towards 0. */
	public float of(Object key, boolean on) { return to(key, on ? 1f : 0f, 18f); }

	public float of(Object key, boolean on, float speed) { return to(key, on ? 1f : 0f, speed); }

	public float to(Object key, float target, float speed) {
		Float cur = values.get(key);
		float v = cur == null ? target : Theme.animations() ? Draw.approach(cur, target, speed, dt) : target;
		values.put(key, v);
		return v;
	}

	public void set(Object key, float value) { values.put(key, value); }
}
