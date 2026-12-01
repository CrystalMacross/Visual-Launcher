package net.visualpvp.ui;

/** ARGB colour helpers. */
public final class Colors {
	private Colors() {}

	public static int alpha(int c) { return c >>> 24; }

	/** Replace the alpha channel. */
	public static int withAlpha(int c, int a) {
		return (Math.max(0, Math.min(255, a)) << 24) | (c & 0xFFFFFF);
	}

	/** Multiply the alpha channel by {@code f} (0..1). */
	public static int fade(int c, float f) {
		return withAlpha(c, Math.round(alpha(c) * Math.max(0f, Math.min(1f, f))));
	}

	public static int lerp(int a, int b, float t) {
		t = Math.max(0f, Math.min(1f, t));
		int aa = a >>> 24, ar = (a >> 16) & 0xFF, ag = (a >> 8) & 0xFF, ab = a & 0xFF;
		int ba = b >>> 24, br = (b >> 16) & 0xFF, bg = (b >> 8) & 0xFF, bb = b & 0xFF;
		return (Math.round(aa + (ba - aa) * t) << 24) | (Math.round(ar + (br - ar) * t) << 16)
			| (Math.round(ag + (bg - ag) * t) << 8) | Math.round(ab + (bb - ab) * t);
	}

	/** Mix towards white (positive) or black (negative) keeping alpha. */
	public static int shade(int c, float amount) {
		int target = amount >= 0 ? 0xFFFFFF : 0x000000;
		return (c & 0xFF000000) | (lerp(c | 0xFF000000, target | 0xFF000000, Math.abs(amount)) & 0xFFFFFF);
	}

	/** Text colours with alpha 0 are invisible since 1.21.6, so default a missing alpha to opaque. */
	public static int opaque(int c) {
		return (c >>> 24) == 0 ? c | 0xFF000000 : c;
	}

	/** Relative luminance (0..1) to pick readable foregrounds. */
	public static float luminance(int c) {
		return (0.2126f * ((c >> 16) & 0xFF) + 0.7152f * ((c >> 8) & 0xFF) + 0.0722f * (c & 0xFF)) / 255f;
	}
}
