package net.cpvpboost.render;

import net.cpvpboost.BoostConfig;
import net.cpvpboost.mixin.ViewAreaAccessor;
import net.minecraft.client.renderer.SectionOcclusionGraph;
import net.minecraft.client.renderer.ViewArea;
import net.minecraft.client.renderer.chunk.SectionRenderDispatcher;
import net.minecraft.core.SectionPos;
import net.minecraft.util.Mth;
import net.minecraft.world.entity.Display;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.Leashable;
import net.minecraft.world.entity.LightningBolt;
import net.minecraft.world.entity.boss.enderdragon.EndCrystal;
import net.minecraft.world.entity.boss.enderdragon.EnderDragon;
import net.minecraft.world.entity.boss.enderdragon.EnderDragonPart;
import net.minecraft.world.entity.monster.Guardian;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.entity.projectile.FishingHook;
import net.minecraft.world.phys.AABB;

/**
 * Occlusion culling for entities and particles.
 *
 * <p>Minecraft already knows which 16x16x16 sections can be seen from the camera: every frame it walks from the
 * camera section through open faces (the "section occlusion graph", the same data that decides which chunk meshes
 * are drawn). A section that this walk never reaches is completely hidden behind opaque blocks, so nothing inside it
 * can be visible either. Vanilla only uses this for blocks; CPVP Boost uses it for entities and particles too.
 *
 * <p>An entity is only skipped if every section its (enlarged) bounding box touches is unreachable. Entities whose
 * picture can reach outside their box are never skipped: players, glowing entities, entities with a name tag,
 * leashed entities, beams (end crystals, guardians), fishing lines, lightning, display entities and very large
 * entities.
 */
public final class Culling {
	/** Extra room around an entity's box, for models, held items and armour that stick out of the hitbox. */
	private static final double MARGIN = 1.0;
	/** Entities wider or taller than this many sections are always drawn. */
	private static final int MAX_SECTIONS_PER_AXIS = 3;

	private static ViewArea viewArea;
	private static SectionOcclusionGraph graph;
	private static long cachedSection = Long.MIN_VALUE;
	private static boolean cachedHidden;

	private Culling() {
	}

	/** Called every frame after Minecraft updated its section occlusion graph. */
	public static void beginFrame(ViewArea area, SectionOcclusionGraph occlusionGraph) {
		viewArea = area;
		graph = occlusionGraph;
		cachedSection = Long.MIN_VALUE;
		BoostStats.newFrame();
	}

	/** Called when the level is unloaded or replaced. */
	public static void reset() {
		viewArea = null;
		graph = null;
		cachedSection = Long.MIN_VALUE;
	}

	public static boolean isEntityHidden(Entity entity) {
		if (!BoostConfig.entityCulling || viewArea == null || alwaysDrawn(entity)) {
			return false;
		}
		BoostStats.frameEntitiesChecked++;
		AABB box = entity.getBoundingBox();
		if (box.hasNaN()) {
			return false;
		}
		int minX = SectionPos.blockToSectionCoord(box.minX - MARGIN);
		int minY = SectionPos.blockToSectionCoord(box.minY - MARGIN);
		int minZ = SectionPos.blockToSectionCoord(box.minZ - MARGIN);
		int maxX = SectionPos.blockToSectionCoord(box.maxX + MARGIN);
		int maxY = SectionPos.blockToSectionCoord(box.maxY + MARGIN);
		int maxZ = SectionPos.blockToSectionCoord(box.maxZ + MARGIN);
		if (maxX - minX >= MAX_SECTIONS_PER_AXIS || maxY - minY >= MAX_SECTIONS_PER_AXIS
				|| maxZ - minZ >= MAX_SECTIONS_PER_AXIS) {
			return false;
		}
		for (int x = minX; x <= maxX; x++) {
			for (int y = minY; y <= maxY; y++) {
				for (int z = minZ; z <= maxZ; z++) {
					if (!isSectionHidden(SectionPos.asLong(x, y, z))) {
						return false;
					}
				}
			}
		}
		BoostStats.frameEntitiesHidden++;
		BoostStats.entitiesHidden++;
		return true;
	}

	public static boolean isPointHidden(double x, double y, double z) {
		if (!BoostConfig.particleCulling || viewArea == null) {
			return false;
		}
		long section = SectionPos.asLong(Mth.floor(x) >> 4, Mth.floor(y) >> 4, Mth.floor(z) >> 4);
		if (section != cachedSection) {
			// Particles come in clouds, so most of them are in the same section as the one before.
			cachedHidden = isSectionHidden(section);
			cachedSection = section;
		}
		if (cachedHidden) {
			BoostStats.frameParticlesHidden++;
			BoostStats.particlesHidden++;
		}
		return cachedHidden;
	}

	/**
	 * A section is hidden when it is inside the loaded view area and the occlusion walk did not reach it. Sections
	 * outside the view area (or above/below the world) are treated as visible, as vanilla does.
	 */
	private static boolean isSectionHidden(long section) {
		SectionRenderDispatcher.RenderSection renderSection = ((ViewAreaAccessor) viewArea).cpvpboost$getRenderSection(section);
		return renderSection != null && renderSection.getSectionNode() == section && graph.getNode(renderSection) == null;
	}

	private static boolean alwaysDrawn(Entity entity) {
		return entity instanceof Player
				|| entity.isCurrentlyGlowing()
				|| entity.hasCustomName()
				|| entity.isCustomNameVisible()
				|| entity instanceof Display
				|| entity instanceof EnderDragon
				|| entity instanceof EnderDragonPart
				|| entity instanceof LightningBolt
				|| entity instanceof FishingHook
				|| entity instanceof Guardian
				|| entity instanceof EndCrystal crystal && crystal.getBeamTarget() != null
				|| entity instanceof Leashable leashable && leashable.isLeashed();
	}
}
