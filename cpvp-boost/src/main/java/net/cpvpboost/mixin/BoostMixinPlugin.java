package net.cpvpboost.mixin;

import java.util.List;
import java.util.Set;

import org.objectweb.asm.tree.ClassNode;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.spongepowered.asm.mixin.extensibility.IMixinConfigPlugin;
import org.spongepowered.asm.mixin.extensibility.IMixinInfo;

import net.fabricmc.loader.api.FabricLoader;

/**
 * Turns CPVP Boost off when a mod is installed that replaces the same parts of the renderer. Sodium (and Iris,
 * which needs Sodium) bring their own chunk renderer and entity culling, so the CPVP Boost hooks would only get in
 * the way. In that case Minecraft starts normally and CPVP Boost does nothing.
 */
public final class BoostMixinPlugin implements IMixinConfigPlugin {
	private static final Logger LOG = LoggerFactory.getLogger("CPVP Boost");
	private static final String[] REPLACING_RENDERERS = { "sodium", "iris", "embeddium", "rubidium", "nvidium" };
	private static String conflict;

	/** The mod that made CPVP Boost turn itself off, or {@code null} when CPVP Boost is active. */
	public static String conflict() {
		return conflict;
	}

	@Override
	public void onLoad(String mixinPackage) {
		for (String id : REPLACING_RENDERERS) {
			if (FabricLoader.getInstance().isModLoaded(id)) {
				conflict = id;
				LOG.warn("CPVP Boost is disabled because {} replaces the same renderer parts.", id);
				return;
			}
		}
	}

	@Override
	public String getRefMapperConfig() {
		return null;
	}

	@Override
	public boolean shouldApplyMixin(String targetClassName, String mixinClassName) {
		return conflict == null;
	}

	@Override
	public void acceptTargets(Set<String> myTargets, Set<String> otherTargets) {
	}

	@Override
	public List<String> getMixins() {
		return null;
	}

	@Override
	public void preApply(String targetClassName, ClassNode targetClass, String mixinClassName, IMixinInfo mixinInfo) {
	}

	@Override
	public void postApply(String targetClassName, ClassNode targetClass, String mixinClassName, IMixinInfo mixinInfo) {
	}
}
