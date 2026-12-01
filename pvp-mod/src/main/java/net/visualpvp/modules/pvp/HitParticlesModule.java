package net.visualpvp.modules.pvp;

import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.world.entity.Entity;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.SliderSetting;

public class HitParticlesModule extends Module {
	private final BoolSetting alwaysCrits = bool("Always Critical", true);
	private final BoolSetting alwaysSharpness = bool("Always Sharpness", false);
	private final SliderSetting multiplier = slider("Multiplier", 2, 1, 10, 1, "x");

	public HitParticlesModule() { super("Hit Particles", "More crit/sharpness particles on hit", Category.PVP, false); }

	public void onAttack(Entity target) {
		for (int i = 0; i < multiplier.i(); i++) {
			if (alwaysCrits.on()) mc.particleEngine.createTrackingEmitter(target, ParticleTypes.CRIT);
			if (alwaysSharpness.on()) mc.particleEngine.createTrackingEmitter(target, ParticleTypes.ENCHANTED_HIT);
		}
	}
}
