package net.visualpvp.modules.visual;

import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.core.particles.SimpleParticleType;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.ModeSetting;
import net.visualpvp.setting.SliderSetting;

/** Local particles at your feet while you walk. Only you see them. */
public class ParticleTrailModule extends Module {
	private final ModeSetting type = mode("Particle", "Flame", "Flame", "Heart", "End Rod", "Soul", "Crit");
	private final SliderSetting amount = slider("Amount", 2, 1, 5, 1);
	private double lastX, lastZ;
	private boolean has;

	public ParticleTrailModule() { super("Particle Trail", "Particles trailing behind you while you walk", Category.VISUAL, false); }

	private SimpleParticleType particle() {
		return switch (type.get()) {
			case "Heart" -> ParticleTypes.HEART;
			case "End Rod" -> ParticleTypes.END_ROD;
			case "Soul" -> ParticleTypes.SOUL_FIRE_FLAME;
			case "Crit" -> ParticleTypes.CRIT;
			default -> ParticleTypes.FLAME;
		};
	}

	@Override
	public void onTick() {
		if (mc.player == null || mc.level == null) { has = false; return; }
		double x = mc.player.getX(), z = mc.player.getZ();
		boolean moving = has && (Math.abs(x - lastX) + Math.abs(z - lastZ)) > 0.01;
		lastX = x;
		lastZ = z;
		has = true;
		if (!moving) return;
		for (int i = 0; i < amount.i(); i++) {
			double ox = (mc.player.getRandom().nextDouble() - 0.5) * 0.6;
			double oz = (mc.player.getRandom().nextDouble() - 0.5) * 0.6;
			mc.level.addParticle(particle(), x + ox, mc.player.getY() + 0.1, z + oz, 0, 0.02, 0);
		}
	}
}
