package net.visualpvp.setting;

import com.google.gson.JsonElement;
import com.google.gson.JsonObject;

import java.awt.Color;

/** ARGB colour with optional "chroma" (animated rainbow). */
public class ColorSetting extends Setting<Integer> {
	public boolean chroma;

	public ColorSetting(String name, int argb) { super(name, argb); }

	/** Current colour, including the chroma animation. */
	public int color() {
		if (!chroma) return value;
		float hue = (System.currentTimeMillis() % 4000L) / 4000f;
		int rgb = Color.HSBtoRGB(hue, 0.65f, 1f) & 0xFFFFFF;
		return (value & 0xFF000000) | rgb;
	}

	public int alpha() { return value >>> 24; }

	public float[] hsb() {
		return Color.RGBtoHSB((value >> 16) & 0xFF, (value >> 8) & 0xFF, value & 0xFF, null);
	}

	public void setHsb(float h, float s, float b) {
		int rgb = Color.HSBtoRGB(h, s, b) & 0xFFFFFF;
		value = (value & 0xFF000000) | rgb;
	}

	public void setAlpha(int a) {
		value = (Math.max(0, Math.min(255, a)) << 24) | (value & 0xFFFFFF);
	}

	public String hex() { return String.format("#%06X", value & 0xFFFFFF); }

	@Override
	public void reset() { super.reset(); chroma = false; }

	@Override
	public JsonElement save() {
		JsonObject o = new JsonObject();
		o.addProperty("argb", value);
		o.addProperty("chroma", chroma);
		return o;
	}

	@Override
	public void load(JsonElement e) {
		if (e.isJsonObject()) {
			JsonObject o = e.getAsJsonObject();
			if (o.has("argb")) value = o.get("argb").getAsInt();
			if (o.has("chroma")) chroma = o.get("chroma").getAsBoolean();
		}
	}
}
