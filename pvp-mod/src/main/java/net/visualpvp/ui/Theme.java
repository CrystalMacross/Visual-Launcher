package net.visualpvp.ui;

import net.visualpvp.VisualPvP;

/** Design tokens: colours, radii and spacing shared by every screen and HUD element. */
public final class Theme {
	private Theme() {}

	// surfaces, darkest to lightest
	public static final int CANVAS = 0xFF07080A;
	public static final int WINDOW = 0xFF0C0D11;
	public static final int SIDEBAR = 0xFF09090C;
	public static final int SURFACE = 0xFF121318;
	public static final int SURFACE_HOVER = 0xFF17181E;
	public static final int SURFACE_ACTIVE = 0xFF1C1D25;
	public static final int FIELD = 0xFF0F1014;
	public static final int OVERLAY = 0xFF15161C;

	// lines
	public static final int BORDER = 0x14FFFFFF;
	public static final int BORDER_STRONG = 0x26FFFFFF;
	public static final int DIVIDER = 0x0EFFFFFF;

	// text
	public static final int TEXT = 0xFFEDEEF2;
	public static final int TEXT_2 = 0xFFA0A1AC;
	public static final int TEXT_3 = 0xFF6A6B77;
	public static final int TEXT_4 = 0xFF4A4B55;

	// status
	public static final int SUCCESS = 0xFF3DD68C;
	public static final int WARNING = 0xFFF5B544;
	public static final int DANGER = 0xFFF2555A;

	// HUD defaults
	public static final int HUD_BG = 0xB80C0D11;

	// radii
	public static final int R_XS = 3, R_SM = 4, R_MD = 6, R_LG = 8, R_XL = 12;

	// spacing (4pt grid)
	public static final int S1 = 4, S2 = 8, S3 = 12, S4 = 16, S5 = 20, S6 = 24;

	/** Screen-scoped accent (e.g. the green Styles editor); 0 = use the client theme. */
	private static int accentOverride, accent2Override;

	public static void overrideAccent(int accent, int accent2) {
		accentOverride = accent;
		accent2Override = accent2;
	}

	public static void clearAccentOverride() { accentOverride = accent2Override = 0; }

	public static int accent() { return accentOverride != 0 ? accentOverride : VisualPvP.accent(); }
	public static int accent2() { return accent2Override != 0 ? accent2Override : VisualPvP.accent2(); }

	/** Accent with the given alpha (0..255). */
	public static int accent(int alpha) { return Colors.withAlpha(accent(), alpha); }

	/** Readable foreground colour on top of an accent fill. */
	public static int onAccent() { return Colors.luminance(accent()) > 0.72f ? 0xFF0B0B0F : 0xFFFFFFFF; }

	/** Menu background colour with the "Menu Opacity" setting applied (text stays opaque). */
	public static int glass(int color) {
		if (VisualPvP.theme() == null) return color;
		return Colors.fade(color, VisualPvP.theme().opacity.f() / 100f);
	}

	public static boolean animations() { return VisualPvP.theme() == null || VisualPvP.theme().animations.on(); }
}
