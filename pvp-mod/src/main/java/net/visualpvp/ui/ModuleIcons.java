package net.visualpvp.ui;

import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.modules.hud.*;
import net.visualpvp.modules.pvp.*;
import net.visualpvp.modules.utility.AutoGGModule;
import net.visualpvp.modules.utility.AutoReconnectModule;
import net.visualpvp.modules.utility.AutoRespawnModule;
import net.visualpvp.modules.utility.ChatTimestampsModule;
import net.visualpvp.modules.utility.ThemeModule;
import net.visualpvp.modules.visual.*;

import java.util.Map;

/** Presentation only: which icon represents a module or category. */
public final class ModuleIcons {
	private ModuleIcons() {}

	private static final Map<Class<? extends Module>, Icon> ICONS = Map.ofEntries(
		Map.entry(FpsModule.class, Icon.GAUGE),
		Map.entry(CpsModule.class, Icon.MOUSE_CLICK),
		Map.entry(PingModule.class, Icon.WIFI),
		Map.entry(KeystrokesModule.class, Icon.KEYBOARD),
		Map.entry(ArmorStatusModule.class, Icon.SHIELD),
		Map.entry(PotionEffectsModule.class, Icon.FLASK),
		Map.entry(CoordinatesModule.class, Icon.MAP_PIN),
		Map.entry(CompassModule.class, Icon.COMPASS),
		Map.entry(ReachModule.class, Icon.RULER),
		Map.entry(ComboModule.class, Icon.FLAME),
		Map.entry(ClockModule.class, Icon.CLOCK),
		Map.entry(SpeedModule.class, Icon.ACTIVITY),
		Map.entry(ServerModule.class, Icon.SERVER),
		Map.entry(MemoryModule.class, Icon.MEMORY),
		Map.entry(TotemModule.class, Icon.HEART_PULSE),
		Map.entry(WatermarkModule.class, Icon.STAMP),
		Map.entry(ToggleSprintModule.class, Icon.FOOTPRINTS),
		Map.entry(CrosshairModule.class, Icon.CROSSHAIR),
		Map.entry(HitColorModule.class, Icon.DROPLET),
		Map.entry(NoHurtCamModule.class, Icon.CAMERA_OFF),
		Map.entry(LowFireModule.class, Icon.FLAME_KINDLING),
		Map.entry(HitParticlesModule.class, Icon.SPARKLES),
		Map.entry(BlockOutlineModule.class, Icon.BOX),
		Map.entry(PredictionModule.class, Icon.ZAP),
		Map.entry(HitboxModule.class, Icon.SCAN),
		Map.entry(ZoomModule.class, Icon.ZOOM_IN),
		Map.entry(FreelookModule.class, Icon.EYE),
		Map.entry(MotionBlurModule.class, Icon.ACTIVITY),
		Map.entry(FullbrightModule.class, Icon.SUN),
		Map.entry(NightVisionModule.class, Icon.EYE),
		Map.entry(TotemTweaksModule.class, Icon.HEART_PULSE),
		Map.entry(StylesModule.class, Icon.PALETTE),
		Map.entry(TrailModule.class, Icon.FOOTPRINTS),
		Map.entry(HurtVignetteModule.class, Icon.DROPLET),
		Map.entry(QuickSwapModule.class, Icon.ARROW_RIGHT),
		Map.entry(TimeChangerModule.class, Icon.SUN_MOON),
		Map.entry(ClearWeatherModule.class, Icon.CLOUD_SUN),
		Map.entry(NoPumpkinModule.class, Icon.EYE_OFF),
		Map.entry(MainMenuModule.class, Icon.PANEL_TOP),
		Map.entry(ThemeModule.class, Icon.PALETTE),
		Map.entry(AutoGGModule.class, Icon.MESSAGE),
		Map.entry(ArmorWarningModule.class, Icon.SHIELD),
		Map.entry(HotbarNumbersModule.class, Icon.LAYERS),
		Map.entry(ItemCounterModule.class, Icon.BOXES),
		Map.entry(PotionBarsModule.class, Icon.FLASK),
		Map.entry(PearlCooldownModule.class, Icon.CLOCK),
		Map.entry(ChatTimestampsModule.class, Icon.MESSAGE),
		Map.entry(AutoRespawnModule.class, Icon.HEART_PULSE),
		Map.entry(AutoReconnectModule.class, Icon.WIFI),
		Map.entry(ParticleTrailModule.class, Icon.SPARKLES),
		Map.entry(ShieldTweaksModule.class, Icon.SHIELD),
		Map.entry(VfxModule.class, Icon.SPARKLES),
		Map.entry(net.visualpvp.modules.utility.PerformanceModule.class, Icon.GAUGE)
	);

	public static Icon of(Module m) { return ICONS.getOrDefault(m.getClass(), Icon.BOX); }

	public static Icon of(Category c) {
		return switch (c) {
			case HUD -> Icon.MONITOR;
			case PVP -> Icon.SWORDS;
			case VISUAL -> Icon.EYE;
			case UTILITY -> Icon.WRENCH;
		};
	}
}
