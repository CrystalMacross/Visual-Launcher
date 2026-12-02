package net.visualpvp.mixin;

import com.llamalad7.mixinextras.injector.wrapoperation.Operation;
import com.llamalad7.mixinextras.injector.wrapoperation.WrapOperation;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.particle.Particle;
import net.minecraft.client.renderer.LevelRenderer;
import net.minecraft.core.BlockPos;
import net.minecraft.util.Mth;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.level.Level;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;
import net.minecraft.world.phys.shapes.VoxelShape;
import net.visualpvp.modules.utility.PerformanceModule;
import net.visualpvp.perf.OpenAir;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

import java.util.List;

/** Performance: skip collision work for particles in open air, and cache their light per tick. */
@Mixin(Particle.class)
public abstract class PerfParticleMixin {
	@Shadow @Final protected ClientLevel level;
	@Shadow protected double x;
	@Shadow protected double y;
	@Shadow protected double z;

	@Unique private long visualpvp$lightTick = Long.MIN_VALUE;
	@Unique private long visualpvp$lightPos;
	@Unique private int visualpvp$light;

	@WrapOperation(method = "move", at = @At(value = "INVOKE",
		target = "Lnet/minecraft/world/entity/Entity;collideBoundingBox(Lnet/minecraft/world/entity/Entity;Lnet/minecraft/world/phys/Vec3;Lnet/minecraft/world/phys/AABB;Lnet/minecraft/world/level/Level;Ljava/util/List;)Lnet/minecraft/world/phys/Vec3;"))
	private Vec3 visualpvp$openAir(Entity entity, Vec3 move, AABB box, Level level, List<VoxelShape> extra, Operation<Vec3> original) {
		if (entity == null && extra.isEmpty() && PerformanceModule.particlePhysics() && OpenAir.clear(level, box, move.x, move.y, move.z))
			return move;
		return original.call(entity, move, box, level, extra);
	}

	@Inject(method = "getLightColor", at = @At("HEAD"), cancellable = true)
	private void visualpvp$cachedLight(float partial, CallbackInfoReturnable<Integer> cir) {
		if (!PerformanceModule.particleLight()) return;
		int bx = Mth.floor(x), by = Mth.floor(y), bz = Mth.floor(z);
		long pos = BlockPos.asLong(bx, by, bz);
		long tick = level.getGameTime();
		if (tick != visualpvp$lightTick || pos != visualpvp$lightPos) {
			BlockPos bp = new BlockPos(bx, by, bz);
			visualpvp$light = level.hasChunkAt(bp) ? LevelRenderer.getLightColor(level, bp) : 0;
			visualpvp$lightTick = tick;
			visualpvp$lightPos = pos;
		}
		cir.setReturnValue(visualpvp$light);
	}
}
