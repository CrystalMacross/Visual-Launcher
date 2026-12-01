package net.visualpvp.modules.pvp;

import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.minecraft.world.entity.boss.enderdragon.EndCrystal;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.BoolSetting;

/**
 * Client-side prediction for crystal and anchor PvP: the result of your own action is applied
 * immediately instead of waiting one round trip for the server, so the next crystal or anchor
 * can be used right away. Anchor changes go through vanilla's block prediction and are corrected
 * automatically if the server disagrees.
 */
public class PredictionModule extends Module {
	public final BoolSetting crystals = bool("Crystal Prediction", true);
	public final BoolSetting anchors = bool("Anchor Prediction", true);

	public PredictionModule() {
		super("Prediction", "Crystals and anchors react instantly, like 0 ping", Category.PVP, false);
	}

	/** Remove a crystal we just hit, if the hit is guaranteed to break it. */
	public void onAttack(Entity target) {
		if (!isEnabled() || !crystals.on() || !(target instanceof EndCrystal crystal)) return;
		if (mc.player == null || mc.level == null || mc.player.isSpectator()) return;
		// Weakness can bring the hit to 0 damage, then the crystal survives: don't predict.
		if (mc.player.getAttributeValue(Attributes.ATTACK_DAMAGE) <= 0) return;
		if (crystal.isRemoved() || crystal.isInvulnerable()) return;
		mc.level.removeEntity(crystal.getId(), Entity.RemovalReason.KILLED);
	}

	public boolean predictAnchors() { return isEnabled() && anchors.on(); }
}
