package net.visualpvp.module;

import net.visualpvp.hud.HudModule;
import net.visualpvp.modules.hud.*;
import net.visualpvp.modules.pvp.*;
import net.visualpvp.modules.utility.AutoGGModule;
import net.visualpvp.modules.utility.AutoReconnectModule;
import net.visualpvp.modules.utility.AutoRespawnModule;
import net.visualpvp.modules.utility.ChatTimestampsModule;
import net.visualpvp.modules.utility.ThemeModule;
import net.visualpvp.modules.visual.*;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

public final class ModuleManager {
	private final List<Module> modules = new ArrayList<>();

	public ModuleManager() {
		// HUD (column 0 = auto-stacked on the left, 1 = right, in this order)
		add(new FpsModule().column(0));
		add(new CpsModule().column(0));
		add(new PingModule().column(0));
		add(new ToggleSprintModule().column(0));
		add(new ReachModule().column(0));
		add(new ComboModule().column(0));
		add(new ClockModule().column(0));
		add(new SpeedModule().column(0));
		add(new ServerModule().column(0));
		add(new MemoryModule().column(0));
		add(new CoordinatesModule().column(0));
		add(new TotemModule().column(0));
		add(new PotionEffectsModule().column(0));
		add(new WatermarkModule().column(1));
		add(new ArmorWarningModule().column(1));
		add(new ItemCounterModule().column(0));
		add(new PearlCooldownModule().column(0));
		add(new PotionBarsModule().column(1));
		add(new HotbarNumbersModule().column(0));
		add(new ArmorStatusModule().column(1));
		add(new KeystrokesModule().column(1));
		add(new CompassModule().column(2));
		// PvP
		add(new CrosshairModule());
		add(new HitColorModule());
		add(new NoHurtCamModule());
		add(new LowFireModule());
		add(new HitParticlesModule());
		add(new BlockOutlineModule());
		add(new PredictionModule());
		add(new HitboxModule());
		add(new QuickSwapModule());
		add(new ShieldTweaksModule());
		// Visual
		add(new ZoomModule());
		add(new FreelookModule());
		add(new MotionBlurModule());
		add(new FullbrightModule());
		add(new NightVisionModule());
		add(new TotemTweaksModule());
		add(new StylesModule());
		add(new TrailModule());
		add(new VfxModule());
		add(new HurtVignetteModule());
		add(new TimeChangerModule());
		add(new ClearWeatherModule());
		add(new NoPumpkinModule());
		add(new MainMenuModule());
		// Utility
		add(new ThemeModule());
		add(new AutoGGModule());
		add(new ChatTimestampsModule());
		add(new AutoRespawnModule());
		add(new AutoReconnectModule());
		add(new ParticleTrailModule());
		add(new net.visualpvp.modules.utility.PerformanceModule());
	}

	private void add(Module m) { modules.add(m); }

	public List<Module> all() { return Collections.unmodifiableList(modules); }

	public List<HudModule> hud() {
		List<HudModule> list = new ArrayList<>();
		for (Module m : modules) if (m instanceof HudModule h) list.add(h);
		return list;
	}

	public <T extends Module> T get(Class<T> type) {
		for (Module m : modules) if (type.isInstance(m)) return type.cast(m);
		throw new IllegalArgumentException("Unknown module " + type);
	}

	public Module byName(String name) {
		for (Module m : modules) if (m.name.equals(name)) return m;
		return null;
	}
}
