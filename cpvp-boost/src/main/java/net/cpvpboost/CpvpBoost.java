package net.cpvpboost;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import net.cpvpboost.mixin.BoostMixinPlugin;
import net.fabricmc.api.ClientModInitializer;

public final class CpvpBoost implements ClientModInitializer {
	private static final Logger LOG = LoggerFactory.getLogger("CPVP Boost");

	@Override
	public void onInitializeClient() {
		BoostConfig.load();
		if (BoostMixinPlugin.conflict() != null) {
			LOG.info("CPVP Boost is inactive ({} is installed).", BoostMixinPlugin.conflict());
			return;
		}
		LOG.info("CPVP Boost active: entity culling {}, particle culling {}, fast chunk rendering {}",
				onOff(BoostConfig.entityCulling), onOff(BoostConfig.particleCulling),
				onOff(BoostConfig.fastChunkRendering));
	}

	private static String onOff(boolean value) {
		return value ? "on" : "off";
	}
}
