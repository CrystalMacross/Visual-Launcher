package net.cpvpboost.gametest;

import java.awt.image.BufferedImage;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

import javax.imageio.ImageIO;

import org.lwjgl.opengl.GL11;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import com.mojang.blaze3d.pipeline.RenderTarget;
import com.mojang.blaze3d.systems.RenderSystem;

import net.cpvpboost.BoostConfig;
import net.cpvpboost.render.BoostStats;
import net.cpvpboost.render.Culling;
import net.fabricmc.fabric.api.client.gametest.v1.FabricClientGameTest;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestServerContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.CloudStatus;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.world.entity.Entity;

/**
 * Starts a real client and checks CPVP Boost in a test world:
 * <ol>
 * <li>a closed stone box with 81 entities inside: they must be culled, entities in front of the box must not,</li>
 * <li>a window in the box: what can be seen through it must be drawn again,</li>
 * <li>screenshots with every optimisation on and off must be identical (nothing visible may change),</li>
 * <li>particles inside the closed box are culled,</li>
 * <li>a frame time benchmark with everything on and off.</li>
 * </ol>
 * Screenshots end up in {@code build/run/clientGameTest/screenshots}, the benchmark in
 * {@code build/run/clientGameTest/cpvp-boost-benchmark.txt}.
 */
public class BoostClientGameTest implements FabricClientGameTest {
	private static final Logger LOG = LoggerFactory.getLogger("CPVP-Boost-Test");

	// The box fills whole sections: x 16..47 (sections 1, 2), y -61..-17 (sections -4..-2), z -64..-17 (sections -4..-2).
	private static final int X0 = 16, X1 = 47, Y0 = -61, Y1 = -17, Z0 = -64, Z1 = -17;
	private static final String HIDDEN_TAG = "boost_hidden";
	private static final String VISIBLE_TAG = "boost_visible";
	/** Camera in front of the box, looking at it (north). */
	private static final String CAMERA_NORTH = "tp @a 32.5 -60 -9.5 180 0";

	private final List<String> report = new ArrayList<>();

	@Override
	public void runTest(ClientGameTestContext context) {
		context.waitForScreen(TitleScreen.class);
		check(BoostConfig.entityCulling && BoostConfig.particleCulling && BoostConfig.fastChunkRendering,
				"all optimisations are on by default");
		check(Files.exists(FabricLoader.getInstance().getConfigDir().resolve("cpvp-boost.json")),
				"the config file is created on the first start");
		context.runOnClient(mc -> {
			mc.options.cloudStatus().set(CloudStatus.OFF);
			// No HUD: chat lines fade out over time and would make two screenshots of the same scene differ.
			mc.options.hideGui = true;
			mc.options.enableVsync().set(false);
			mc.getWindow().updateVsync(false);
		});

		// Small window while the world loads: with software rendering a big window is too slow for the test server.
		context.getInput().resizeWindow(480, 270);
		try (TestSingleplayerContext sp = context.worldBuilder().create()) {
			sp.getClientWorld().waitForChunksRender();
			TestServerContext server = sp.getServer();
			server.runCommand("gamemode creative @a");
			server.runCommand("time set noon");
			server.runCommand("weather clear");
			server.runCommand(CAMERA_NORTH);
			context.waitTicks(5);
			sp.getClientWorld().waitForChunksRender();

			buildOpenBox(context, server);
			context.getInput().resizeWindow(960, 540);
			context.waitTicks(5);
			sp.getClientWorld().waitForChunksRender();

			entityCulling(context, sp, server);
			particleCulling(context, server);
			benchmark(context, sp, server);
		}
		writeReport();
	}

	// ---- scene --------------------------------------------------------------------------------------------------

	private void buildOpenBox(ClientGameTestContext context, TestServerContext server) {
		// North, west and east wall and the roof. The south side (facing the camera) stays open for now, so all
		// sections inside the box are seen once and compiled, like in a real game where you walked past them.
		server.runCommand(fill(X0, Y0, Z0, X1, Y1, Z0));
		server.runCommand(fill(X0, Y0, Z0, X0, Y1, Z1));
		server.runCommand(fill(X1, Y0, Z0, X1, Y1, Z1));
		server.runCommand(fill(X0, Y1, Z0, X1, Y1, Z1));

		String[] kinds = {
			"villager ~ ~ ~ {NoAI:1b,Silent:1b,PersistenceRequired:1b}",
			"armor_stand ~ ~ ~ {ShowArms:1b}",
			"pig ~ ~ ~ {NoAI:1b,Silent:1b,PersistenceRequired:1b}",
			"end_crystal ~ ~ ~ {ShowBottom:0b}",
			"cow ~ ~ ~ {NoAI:1b,Silent:1b,PersistenceRequired:1b}",
		};
		int n = 0;
		// 9 x 9 entities, at least two blocks away from every section that can be seen once the box is closed.
		for (int x = 19; x <= 43; x += 3) {
			for (int z = -61; z <= -37; z += 3) {
				String kind = kinds[n++ % kinds.length];
				server.runCommand(summon(kind, x + 0.5, -60, z + 0.5, HIDDEN_TAG));
			}
		}
		// Between the camera and the box, always visible.
		server.runCommand(summon(kinds[1], 29.5, -60, -14.5, VISIBLE_TAG));
		server.runCommand(summon(kinds[1], 35.5, -60, -14.5, VISIBLE_TAG));
		server.runCommand(summon(kinds[2], 27.5, -60, -15.0, VISIBLE_TAG));
		server.runCommand(summon(kinds[0], 37.5, -60, -15.0, VISIBLE_TAG));
		server.runCommand(summon(kinds[3], 30.5, -60, -15.0, VISIBLE_TAG));
		context.waitTicks(10);
		// Freeze the world: no animations, so screenshots of the same scene are comparable pixel by pixel.
		server.runCommand("tick freeze");
		context.waitTicks(5);
	}

	private static String fill(int x0, int y0, int z0, int x1, int y1, int z1) {
		return "fill " + x0 + " " + y0 + " " + z0 + " " + x1 + " " + y1 + " " + z1 + " minecraft:stone";
	}

	private static String summon(String kind, double x, double y, double z, String tag) {
		String withTag = kind.replaceFirst("\\{", "{Tags:[\"" + tag + "\"],");
		return String.format(Locale.ROOT, "summon %s", withTag.replaceFirst("~ ~ ~", x + " " + y + " " + z));
	}

	// ---- entity culling ---------------------------------------------------------------------------------------

	private void entityCulling(ClientGameTestContext context, TestSingleplayerContext sp, TestServerContext server) {
		context.waitTicks(3);
		int inBox = count(context, HIDDEN_TAG);
		int inFront = count(context, VISIBLE_TAG);
		check(inBox == 81 && inFront == 5, "the client sees all 86 test entities (" + inBox + " + " + inFront + ")");
		check(hidden(context, HIDDEN_TAG) == 0, "nothing is culled while the box is open");
		int openDrawn = drawnEntities(context);
		check(openDrawn >= 86, "vanilla draws all entities in the open box (" + openDrawn + ")");

		// Close the box. Vanilla keeps sections it once saw in the visible set until it rebuilds the occlusion graph
		// (it does that when the camera moves), so ask for a rebuild like a camera move would.
		server.runCommand(fill(X0, Y0, Z1, X1, Y1, Z1));
		lookAround(context, sp, server);
		check(hidden(context, HIDDEN_TAG) == 81, "all 81 entities inside the closed box are culled");
		check(hidden(context, VISIBLE_TAG) == 0, "the 5 entities in front of the box are still drawn");
		int drawnOn = drawnEntities(context);
		setAll(context, false);
		int drawnOff = drawnEntities(context);
		check(drawnOff >= 86, "without CPVP Boost vanilla still draws the hidden entities (" + drawnOff + ")");
		check(drawnOff - drawnOn == 81, "CPVP Boost skips exactly the 81 hidden entities (" + drawnOff + " -> " + drawnOn + ")");
		report.add("Closed box: entities drawn per frame " + drawnOff + " (vanilla) -> " + drawnOn + " (CPVP Boost)");
		sameImage(context, "closed-box");

		// A window in the box: everything that can be seen through it must be drawn again.
		server.runCommand("fill 31 -59 " + Z1 + " 34 -56 " + Z1 + " minecraft:air");
		settle(context, sp);
		check(!hiddenAt(context, 34.5, -36.5), "the entity behind the window is drawn again");
		int behindWindow = 81 - hidden(context, HIDDEN_TAG);
		check(behindWindow > 0, "entities that can be seen through the window are drawn (" + behindWindow + " of 81)");
		sameImage(context, "window");
		server.runCommand(fill(31, -59, Z1, 34, -56, Z1));
		settle(context, sp);
		check(hidden(context, HIDDEN_TAG) == 81, "closing the window culls the entities again");
	}

	/**
	 * Looks up once and back, like a player does. Minecraft only rebuilds the meshes of changed sections when they are
	 * on screen; until then it keeps using what it knew about them before (for blocks and for CPVP Boost alike).
	 */
	private static void lookAround(ClientGameTestContext context, TestSingleplayerContext sp, TestServerContext server) {
		server.runCommand("tp @a 32.5 -60 -9.5 180 -90");
		settle(context, sp);
		server.runCommand(CAMERA_NORTH);
		settle(context, sp);
	}

	/** Waits until the changed sections are compiled and the occlusion graph is rebuilt. */
	private static void settle(ClientGameTestContext context, TestSingleplayerContext sp) {
		context.waitTicks(4);
		sp.getClientWorld().waitForChunksRender();
		context.runOnClient(mc -> mc.levelRenderer.needsUpdate());
		context.waitTicks(10);
		sp.getClientWorld().waitForChunksRender();
		context.waitTicks(4);
	}

	/** Takes the same picture with every optimisation off and on; nothing visible may change. */
	private void sameImage(ClientGameTestContext context, String name) {
		setAll(context, false);
		context.waitTicks(3);
		Path off = context.takeScreenshot("boost-" + name + "-off");
		setAll(context, true);
		context.waitTicks(3);
		Path on = context.takeScreenshot("boost-" + name + "-on");
		long different = differentPixels(off, on);
		check(different == 0, "screenshot '" + name + "' is identical with CPVP Boost on and off (" + different + " pixels differ)");
	}

	private static long differentPixels(Path a, Path b) {
		try {
			BufferedImage first = ImageIO.read(a.toFile());
			BufferedImage second = ImageIO.read(b.toFile());
			if (first.getWidth() != second.getWidth() || first.getHeight() != second.getHeight()) {
				return Long.MAX_VALUE;
			}
			long different = 0;
			for (int y = 0; y < first.getHeight(); y++) {
				for (int x = 0; x < first.getWidth(); x++) {
					if (first.getRGB(x, y) != second.getRGB(x, y)) {
						different++;
					}
				}
			}
			return different;
		} catch (IOException e) {
			throw new AssertionError("could not read screenshots", e);
		}
	}

	private static void setAll(ClientGameTestContext context, boolean on) {
		context.runOnClient(mc -> {
			BoostConfig.entityCulling = on;
			BoostConfig.particleCulling = on;
			BoostConfig.fastChunkRendering = on;
		});
	}

	private static int count(ClientGameTestContext context, String tag) {
		return context.computeOnClient(mc -> tagged(mc, tag).size());
	}

	private static int hidden(ClientGameTestContext context, String tag) {
		return context.computeOnClient(mc -> {
			boolean before = BoostConfig.entityCulling;
			BoostConfig.entityCulling = true;
			int hidden = 0;
			for (Entity entity : tagged(mc, tag)) {
				if (Culling.isEntityHidden(entity)) {
					hidden++;
				}
			}
			BoostConfig.entityCulling = before;
			return hidden;
		});
	}

	private static boolean hiddenAt(ClientGameTestContext context, double x, double z) {
		return context.computeOnClient(mc -> {
			for (Entity entity : tagged(mc, HIDDEN_TAG)) {
				if (Math.abs(entity.getX() - x) < 0.1 && Math.abs(entity.getZ() - z) < 0.1) {
					return Culling.isEntityHidden(entity);
				}
			}
			throw new AssertionError("no test entity at " + x + " " + z);
		});
	}

	/** The test entities: inside the box ({@link #HIDDEN_TAG}) or between the camera and the box. Entity tags are not
	 * sent to clients, so the client tells them apart by position. */
	private static List<Entity> tagged(Minecraft mc, String tag) {
		boolean inside = HIDDEN_TAG.equals(tag);
		List<Entity> result = new ArrayList<>();
		for (Entity entity : mc.level.entitiesForRendering()) {
			if (entity == mc.player || entity.getX() < X0 || entity.getX() > X1 + 1) {
				continue;
			}
			boolean inBox = entity.getZ() < Z1 && entity.getZ() > Z0 && entity.getY() < Y1;
			boolean inFront = entity.getZ() > Z1 + 0.5 && entity.getZ() < -13;
			if (inside ? inBox : inFront) {
				result.add(entity);
			}
		}
		return result;
	}

	/** How many entities the last rendered frame handed to the entity renderers. */
	private static int drawnEntities(ClientGameTestContext context) {
		context.waitTicks(2);
		return context.computeOnClient(mc -> BoostStats.frameEntitiesDrawn);
	}

	// ---- particle culling -------------------------------------------------------------------------------------

	private void particleCulling(ClientGameTestContext context, TestServerContext server) {
		setAll(context, true);
		context.runOnClient(mc -> mc.particleEngine.clearParticles());
		// Particles only move into the particle engine on a game tick, so the world runs again for this part.
		server.runCommand("tick unfreeze");
		server.runCommand("particle minecraft:end_rod 32 -45 -48 8 8 8 0 600 force");
		server.runCommand("particle minecraft:end_rod 32.5 -58 -14.5 2 1 1 0 60 force");
		context.waitTicks(2);
		int hidden = context.computeOnClient(mc -> BoostStats.frameParticlesHidden);
		check(hidden >= 400, "particles inside the closed box are culled (" + hidden + " in the last frame)");
		context.runOnClient(mc -> BoostConfig.particleCulling = false);
		context.waitTicks(1);
		check(context.computeOnClient(mc -> BoostStats.frameParticlesHidden) == 0, "with particle culling off nothing is culled");
		context.runOnClient(mc -> BoostConfig.particleCulling = true);
		report.add("Closed box: particles culled per frame " + hidden);
		context.runOnClient(mc -> mc.particleEngine.clearParticles());
		server.runCommand("tick freeze");
		context.waitTicks(2);
	}

	// ---- benchmark --------------------------------------------------------------------------------------------

	private void benchmark(ClientGameTestContext context, TestSingleplayerContext sp, TestServerContext server) {
		// Small frames: software rendering spends most of its time filling pixels, a real graphics card does not.
		// With few pixels the frame time is mostly the CPU work that CPVP Boost saves, as on a gaming PC.
		context.getInput().resizeWindow(320, 180);
		// A "mob farm" behind the wall: 405 more entities floating inside the closed box (486 in total).
		server.runCommand("tick unfreeze");
		String[] kinds = { "armor_stand", "villager", "pig", "cow", "end_crystal" };
		int n = 0;
		for (int y = -55; y <= -27; y += 7) {
			for (int x = 19; x <= 43; x += 3) {
				for (int z = -61; z <= -37; z += 3) {
					server.runCommand(String.format(Locale.ROOT, "summon %s %d.5 %d %d.5 {NoGravity:1b,NoAI:1b,Silent:1b,PersistenceRequired:1b}",
							kinds[n++ % kinds.length], x, y, z));
				}
			}
		}
		context.waitTicks(10);
		server.runCommand("tick freeze");
		context.waitTicks(2);
		lookAround(context, sp, server);
		int inBox = count(context, HIDDEN_TAG);
		check(inBox == 486, "the client sees the 486 entities of the mob farm (" + inBox + ")");

		long drawsBefore = context.computeOnClient(mc -> BoostStats.fastDrawCalls);
		bench(context, sp, server, "486 entities hidden behind a wall", CAMERA_NORTH);
		String notHidden = context.computeOnClient(mc -> {
			java.util.TreeMap<String, Integer> where = new java.util.TreeMap<>();
			for (Entity entity : tagged(mc, HIDDEN_TAG)) {
				if (!Culling.isEntityHidden(entity)) {
					where.merge(String.format(Locale.ROOT, "y=%.0f %s", entity.getY(), entity.getType().toShortString()), 1, Integer::sum);
				}
			}
			return where.toString();
		});
		check(notHidden.equals("{}"), "all 486 entities of the mob farm are culled (not culled: " + notHidden + ")");
		bench(context, sp, server, "open terrain", "tp @a 32.5 -60 -9.5 0 10");
		long draws = context.computeOnClient(mc -> BoostStats.fastDrawCalls) - drawsBefore;
		long skipped = context.computeOnClient(mc -> BoostStats.skippedBinds);
		long matrices = context.computeOnClient(mc -> BoostStats.sharedMatrices);
		check(draws > 0, "the fast chunk draw loop is used (" + draws + " draws)");
		check(skipped > 0, "redundant buffer and vertex array binds are skipped (" + skipped + ")");
		check(matrices > 0, "sections share one camera matrix (" + matrices + " copies saved)");
	}

	private void bench(ClientGameTestContext context, TestSingleplayerContext sp, TestServerContext server, String scene, String tp) {
		server.runCommand(tp);
		settle(context, sp);
		// Alternating rounds, so that the machine getting faster or slower during the run hits both sides alike.
		int rounds = 6;
		int frames = 200;
		double[] off = new double[rounds];
		double[] on = new double[rounds];
		long drawsBefore = context.computeOnClient(mc -> BoostStats.fastDrawCalls);
		long skippedBefore = context.computeOnClient(mc -> BoostStats.skippedBinds);
		int[] entitiesOff = new int[1];
		for (int i = 0; i < rounds; i++) {
			off[i] = frameMillis(context, false, frames);
			entitiesOff[0] = context.computeOnClient(mc -> BoostStats.frameEntitiesDrawn);
			on[i] = frameMillis(context, true, frames);
		}
		// Only frames with CPVP Boost count draws and skipped binds.
		long onFrames = (long) rounds * (frames + 20);
		long chunkDraws = (context.computeOnClient(mc -> BoostStats.fastDrawCalls) - drawsBefore) / onFrames;
		long skipped = (context.computeOnClient(mc -> BoostStats.skippedBinds) - skippedBefore) / onFrames;
		int entitiesOn = context.computeOnClient(mc -> BoostStats.frameEntitiesDrawn);
		double offMs = median(off);
		double onMs = median(on);
		// Vanilla per chunk draw: uniform buffer, vertex array, vertex buffer, index buffer, draw = 5 OpenGL calls.
		String line = String.format(Locale.ROOT,
				"%s: vanilla %.2f ms (%.0f FPS), CPVP Boost %.2f ms (%.0f FPS), %+.1f%% FPS; entities drawn per frame %d -> %d;"
						+ " %d chunk draws per frame, %d of about %d OpenGL calls for them saved",
				scene, offMs, 1000 / offMs, onMs, 1000 / onMs, (offMs / onMs - 1) * 100, entitiesOff[0], entitiesOn,
				chunkDraws, skipped, chunkDraws * 5);
		LOG.info("[BOOST-BENCH] {}", line);
		report.add(line);
		setAll(context, true);
	}

	private static double median(double[] values) {
		double[] sorted = values.clone();
		java.util.Arrays.sort(sorted);
		int mid = sorted.length / 2;
		return sorted.length % 2 == 1 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
	}

	/** Renders frames back to back on the client thread, like the game loop without the FPS limit. */
	private static double frameMillis(ClientGameTestContext context, boolean on, int frames) {
		setAll(context, on);
		return context.computeOnClient(mc -> {
			RenderTarget target = mc.getMainRenderTarget();
			for (int i = 0; i < 20; i++) {
				renderFrame(mc, target);
			}
			GL11.glFinish();
			long start = System.nanoTime();
			for (int i = 0; i < frames; i++) {
				renderFrame(mc, target);
			}
			GL11.glFinish();
			return (System.nanoTime() - start) / 1_000_000.0 / frames;
		});
	}

	private static void renderFrame(Minecraft mc, RenderTarget target) {
		RenderSystem.getDevice().createCommandEncoder().clearColorAndDepthTextures(target.getColorTexture(), 0,
				target.getDepthTexture(), 1.0);
		mc.gameRenderer.render(mc.getDeltaTracker(), true);
		target.blitToScreen();
		mc.getWindow().updateDisplay(null);
	}

	// ---- helpers ----------------------------------------------------------------------------------------------

	private void writeReport() {
		Path file = FabricLoader.getInstance().getGameDir().resolve("cpvp-boost-benchmark.txt");
		try {
			Files.writeString(file, String.join(System.lineSeparator(), report) + System.lineSeparator(), StandardCharsets.UTF_8);
		} catch (IOException e) {
			LOG.warn("could not write {}", file, e);
		}
		for (String line : report) {
			LOG.info("[BOOST-RESULT] {}", line);
		}
	}

	private static void check(boolean ok, String what) {
		if (!ok) {
			throw new AssertionError("CPVP Boost check failed: " + what);
		}
		LOG.info("[BOOST-TEST] ok: {}", what);
	}
}
