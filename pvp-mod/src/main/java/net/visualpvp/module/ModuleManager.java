package net.visualpvp.module;

import net.visualpvp.hud.HudModule;
import net.visualpvp.modules.hud.*;
import net.visualpvp.modules.pvp.*;
import net.visualpvp.modules.utility.AutoGGModule;
import net.visualpvp.modules.utility.ThemeModule;
import net.visualpvp.modules.visual.*;

import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

public final class ModuleManager {
	private final List<Module> modules = new ArrayList<>();

	public ModuleManager() {
		// HUD
		add(new FpsModule());
		add(new CpsModule());
		add(new PingModule());
		add(new KeystrokesModule());
		add(new ArmorStatusModule());
		add(new PotionEffectsModule());
		add(new CoordinatesModule());
		add(new CompassModule());
		add(new ReachModule());
		add(new ComboModule());
		add(new ClockModule());
		add(new SpeedModule());
		add(new ServerModule());
		add(new MemoryModule());
		add(new TotemModule());
		add(new WatermarkModule());
		// PvP
		add(new ToggleSprintModule());
		add(new CrosshairModule());
		add(new HitColorModule());
		add(new NoHurtCamModule());
		add(new LowFireModule());
		add(new HitParticlesModule());
		add(new BlockOutlineModule());
		// Visual
		add(new ZoomModule());
		add(new FreelookModule());
		add(new FullbrightModule());
		add(new TimeChangerModule());
		add(new ClearWeatherModule());
		add(new NoPumpkinModule());
		add(new MainMenuModule());
		// Utility
		add(new ThemeModule());
		add(new AutoGGModule());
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
