package net.visualpvp.perf;

import net.minecraft.core.BlockPos;
import net.minecraft.util.Mth;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.LevelChunk;
import net.minecraft.world.level.chunk.LevelChunkSection;
import net.minecraft.world.level.chunk.status.ChunkStatus;
import net.minecraft.world.phys.AABB;

/**
 * Cheap pre-check for particle movement: most particles fly through empty air,
 * where the full collision pass (shape collection, list building, sweep test)
 * always returns the movement unchanged. If every block the swept box can touch
 * has no collision shape at all, the result is known without doing that work.
 */
public final class OpenAir {
	private OpenAir() {}

	/** Larger sweeps fall back to the vanilla path. */
	private static final int MAX_BLOCKS = 48;

	public static boolean clear(Level level, AABB box, double dx, double dy, double dz) {
		AABB swept = box.expandTowards(dx, dy, dz);
		// one block of margin: fences, walls and similar shapes reach past their own cell
		int x0 = Mth.floor(swept.minX) - 1, x1 = Mth.floor(swept.maxX) + 1;
		int y0 = Mth.floor(swept.minY) - 1, y1 = Mth.floor(swept.maxY) + 1;
		int z0 = Mth.floor(swept.minZ) - 1, z1 = Mth.floor(swept.maxZ) + 1;
		if ((x1 - x0 + 1) * (y1 - y0 + 1) * (z1 - z0 + 1) > MAX_BLOCKS) return false;

		BlockPos.MutableBlockPos pos = new BlockPos.MutableBlockPos();
		for (int cx = x0 >> 4; cx <= x1 >> 4; cx++) {
			for (int cz = z0 >> 4; cz <= z1 >> 4; cz++) {
				ChunkAccess access = level.getChunkSource().getChunk(cx, cz, ChunkStatus.FULL, false);
				if (!(access instanceof LevelChunk chunk) || chunk.isEmpty()) return false;
				LevelChunkSection[] sections = chunk.getSections();
				int ax = Math.max(x0, cx << 4), bx = Math.min(x1, (cx << 4) + 15);
				int az = Math.max(z0, cz << 4), bz = Math.min(z1, (cz << 4) + 15);
				for (int y = y0; y <= y1; y++) {
					int si = chunk.getSectionIndex(y);
					if (si < 0 || si >= sections.length) continue;
					LevelChunkSection section = sections[si];
					if (section.hasOnlyAir()) continue;
					for (int x = ax; x <= bx; x++) {
						for (int z = az; z <= bz; z++) {
							BlockState state = section.getBlockState(x & 15, y & 15, z & 15);
							if (state.isAir()) continue;
							pos.set(x, y, z);
							if (!state.getCollisionShape(level, pos).isEmpty()) return false;
						}
					}
				}
			}
		}
		return true;
	}
}
