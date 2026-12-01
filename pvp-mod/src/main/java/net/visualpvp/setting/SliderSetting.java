package net.visualpvp.setting;

import com.google.gson.JsonElement;
import com.google.gson.JsonPrimitive;

public class SliderSetting extends Setting<Double> {
	public final double min, max, step;
	public final String suffix;

	public SliderSetting(String name, double def, double min, double max, double step, String suffix) {
		super(name, def);
		this.min = min; this.max = max; this.step = step; this.suffix = suffix;
	}

	public SliderSetting(String name, double def, double min, double max, double step) {
		this(name, def, min, max, step, "");
	}

	@Override
	public void set(Double v) {
		double c = Math.max(min, Math.min(max, v));
		if (step > 0) c = Math.round(c / step) * step;
		this.value = Math.max(min, Math.min(max, c));
	}

	public float f() { return value.floatValue(); }
	public int i() { return (int) Math.round(value); }

	public String display() {
		String s = step >= 1 ? String.valueOf(i()) : String.format(java.util.Locale.ROOT, step >= 0.1 ? "%.1f" : "%.2f", value);
		return s + suffix;
	}

	@Override public JsonElement save() { return new JsonPrimitive(value); }
	@Override public void load(JsonElement e) { if (e.isJsonPrimitive()) set(e.getAsDouble()); }
}
