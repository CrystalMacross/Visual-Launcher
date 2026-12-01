package net.visualpvp.modules.pvp;

import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.prediction.AnchorPrediction;
import net.visualpvp.prediction.CrystalPrediction;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ModeSetting;

/**
 * Crystal and anchor prediction: your own crystal hits, placements and anchor detonations show
 * up the moment you click instead of a ping later. The server still decides what really happens;
 * anything it does not confirm in time is put back.
 *
 * Behaviour mirrors Allyly Opti 1.3.9 (MIT licence, by Allyly), see licenses/allyly-opti-MIT.txt.
 */
public class PredictionModule extends Module {
	public static final String PING_BASED = "Ping-based", FAST = "Fast (300 ms)", PATIENT = "Patient (1000 ms)";
	public static final String INVISIBLE = "Invisible (safe)", CLIENT_AIR = "Client-side air (risky)";

	// crystals
	public final BoolSetting crystals = bool("Crystal Optimizer", true);
	public final BoolSetting crystalRemoval = bool("Crystal: Client-side removal", true).visibleWhen(crystals::on);
	public final BoolSetting crystalPlacement = bool("Crystal: Client-side placement", true).visibleWhen(crystals::on);
	public final BoolSetting crystalExplosion = bool("Crystal: Instant explosion effect", true).visibleWhen(crystals::on);
	public final BoolSetting crystalClicks = bool("Crystal: Instant clicks", true).visibleWhen(crystals::on);
	public final ModeSetting resync = mode("Crystal: Resync", PING_BASED, PING_BASED, FAST, PATIENT).visibleWhen(crystals::on);
	// anchors
	public final BoolSetting anchors = bool("Anchor Optimizer", true);
	public final BoolSetting anchorChargeSound = bool("Anchor: Instant charge sound", true).visibleWhen(anchors::on);
	public final BoolSetting anchorRemoval = bool("Anchor: Instant visual removal", true).visibleWhen(anchors::on);
	public final ModeSetting anchorPlaceholder = mode("Anchor: Hidden block", INVISIBLE, INVISIBLE, CLIENT_AIR).visibleWhen(() -> anchors.on() && anchorRemoval.on());
	public final BoolSetting anchorClicks = bool("Anchor: Instant clicks", true).visibleWhen(anchors::on);

	public PredictionModule() {
		super("Prediction", "Crystals and anchors react the moment you click, like 0 ping", Category.PVP, false);
	}

	public boolean crystalsActive() { return isEnabled() && crystals.on(); }
	public boolean anchorsActive() { return isEnabled() && anchors.on(); }

	@Override
	public void onTick() {
		// trackers tick every frame through VisualPvP, also to clean up after the module is turned off
	}

	@Override
	protected void onDisable() {
		CrystalPrediction.clearAll();
		AnchorPrediction.clearAll();
	}
}
