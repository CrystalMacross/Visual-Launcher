package net.visualpvp.styles;

import com.mojang.blaze3d.platform.NativeImage;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.client.renderer.texture.DynamicTexture;
import net.minecraft.resources.Identifier;
import net.minecraft.server.packs.PackType;
import net.minecraft.server.packs.resources.IoSupplier;
import org.joml.Matrix3x2f;
import org.jspecify.annotations.Nullable;

import java.io.ByteArrayInputStream;
import java.io.InputStream;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * Preview textures for style cards, loaded straight from the pack zips (or the vanilla jar) so
 * every style can be shown without applying it. Blocks are drawn as isometric cubes.
 */
public final class StylePreviews {
	private record Tex(Identifier id, int w, int h) {}
	private record Preview(@Nullable Tex top, @Nullable Tex side) {}

	private static final Map<String, Preview> CACHE = new HashMap<>();
	private static int next;

	private StylePreviews() {}

	private static final List<String> CRYSTAL_ENTITY = List.of("entity/end_crystal/end_crystal.png", "entity/end_crystal.png");
	private static final List<String> OBSIDIAN = List.of("block/obsidian.png");

	/** Draw the preview of {@code style} for {@code c} centred in the box. */
	public static void draw(GuiGraphics g, StyleCategory c, String style, int x, int y, int size) {
		if (c == StyleCategory.CRYSTAL && crystalOnObsidian(g, style, x, y, size)) return;
		Preview p = CACHE.computeIfAbsent(c.name() + "|" + style, k -> load(c, style));
		if (p.top() == null) {
			g.renderItem(new net.minecraft.world.item.ItemStack(c.icon), x + (size - 16) / 2, y + (size - 16) / 2);
			return;
		}
		if (c.isBlock()) cube(g, p.top(), p.side() != null ? p.side() : p.top(), x, y, size);
		else if (c == StyleCategory.SHIELD && p.top().w() >= 64) shieldFront(g, p.top(), x, y, size);
		else flat(g, p.top(), x, y, size);
	}

	/**
	 * A placed crystal the way it looks in game: the entity texture's glass cube with the core
	 * inside, floating on obsidian (the pack's own obsidian, else the current obsidian style).
	 */
	private static boolean crystalOnObsidian(GuiGraphics g, String style, int x, int y, int size) {
		String obsidianStyle = !StyleManager.DEFAULT.equals(style) && StyleManager.pack(style).map(p -> p.has(StyleCategory.OBSIDIAN)).orElse(false)
			? style : StyleManager.selected(StyleCategory.OBSIDIAN);
		Preview p = CACHE.computeIfAbsent("CRYSTAL_ON|" + style + "|" + obsidianStyle, k -> {
			Tex crystal = texture(style, CRYSTAL_ENTITY);
			if (crystal == null && !StyleManager.DEFAULT.equals(style) && StyleManager.readTexture(style, StyleCategory.CRYSTAL.preview) != null) {
				return new Preview(null, null); // pack only changes the item sprite: show that instead
			}
			if (crystal == null) crystal = texture(StyleManager.DEFAULT, CRYSTAL_ENTITY);
			Tex obsidian = texture(obsidianStyle, OBSIDIAN);
			if (obsidian == null) obsidian = texture(StyleManager.DEFAULT, OBSIDIAN);
			return new Preview(crystal, obsidian);
		});
		if (p.top() == null || p.side() == null) return false;
		Tex crystal = p.top(), obsidian = p.side();
		// obsidian block at the bottom
		int block = Math.round(size * 0.56f);
		int bx = x + (size - block) / 2, by = y + size - block;
		cube(g, obsidian, obsidian, bx, by, block);
		// crystal: core first, the translucent glass around it
		int glass = Math.round(size * 0.44f);
		int gx = x + (size - glass) / 2, gy = by - glass + Math.round(block * 0.12f) - Math.round(size * 0.06f);
		int core = Math.round(glass * 0.6f);
		float k = crystal.w() / 64f;
		regionCube(g, crystal, gx + (glass - core) / 2, gy + (glass - core) / 2, core, 32, 0, k);
		regionCube(g, crystal, gx, gy, glass, 0, 0, k);
		return true;
	}

	/** Cube using the box UV layout of an 8x8x8 model part starting at (u0, v0) on a 64-wide texture. */
	private static void regionCube(GuiGraphics g, Tex t, int x, int y, int size, int u0, int v0, float k) {
		float a = size / 2f, b = size / 4f, h = size / 2f;
		float cx = x + size / 2f;
		faceRegion(g, t, new Matrix3x2f(a / 16, b / 16, -a / 16, b / 16, cx, y), u0 + 8, v0, k, 0xFFFFFFFF);
		faceRegion(g, t, new Matrix3x2f(a / 16, b / 16, 0, h / 16, cx - a, y + b), u0 + 8, v0 + 8, k, 0xFFB4B4B4);
		faceRegion(g, t, new Matrix3x2f(a / 16, -b / 16, 0, h / 16, cx, y + 2 * b), u0 + 16, v0 + 8, k, 0xFFD8D8D8);
	}

	private static void faceRegion(GuiGraphics g, Tex t, Matrix3x2f m, int u, int v, float k, int tint) {
		var pose = g.pose();
		pose.pushMatrix();
		pose.mul(m);
		g.blit(RenderPipelines.GUI_TEXTURED, t.id(), 0, 0, u * k, v * k, 16, 16, Math.round(8 * k), Math.round(8 * k), t.w(), t.h(), tint);
		pose.popMatrix();
	}

	/** Free all loaded preview textures. */
	public static void clear() {
		var tm = Minecraft.getInstance().getTextureManager();
		for (Preview p : CACHE.values()) {
			if (p.top() != null) tm.release(p.top().id());
			if (p.side() != null && p.side() != p.top()) tm.release(p.side().id());
		}
		CACHE.clear();
	}

	private static Preview load(StyleCategory c, String style) {
		Tex top = texture(style, c.preview);
		Tex side = c.isBlock() ? texture(style, c.side) : null;
		// a pack may only replace some faces: fall back to vanilla for the rest
		if (top == null && !StyleManager.DEFAULT.equals(style)) top = texture(StyleManager.DEFAULT, c.preview);
		if (c.isBlock() && side == null && !StyleManager.DEFAULT.equals(style)) side = texture(StyleManager.DEFAULT, c.side);
		return new Preview(top, side);
	}

	private static @Nullable Tex texture(String style, List<String> candidates) {
		try {
			byte[] data = StyleManager.DEFAULT.equals(style) ? vanilla(candidates) : StyleManager.readTexture(style, candidates);
			if (data == null) return null;
			NativeImage img = NativeImage.read(new ByteArrayInputStream(data));
			Identifier id = Identifier.fromNamespaceAndPath("visualpvp", "style_preview/" + (next++));
			Minecraft.getInstance().getTextureManager().register(id, new DynamicTexture(id::toString, img));
			return new Tex(id, img.getWidth(), img.getHeight());
		} catch (Exception e) {
			return null;
		}
	}

	private static byte @Nullable [] vanilla(List<String> candidates) throws Exception {
		var pack = Minecraft.getInstance().getVanillaPackResources();
		for (String c : candidates) {
			IoSupplier<InputStream> res = pack.getResource(PackType.CLIENT_RESOURCES, Identifier.withDefaultNamespace("textures/" + c));
			if (res != null) try (InputStream in = res.get()) { return in.readAllBytes(); }
		}
		return null;
	}

	/** First square frame of a (possibly animated) texture. */
	private static int frame(Tex t) { return Math.min(t.w(), t.h()); }

	private static void flat(GuiGraphics g, Tex t, int x, int y, int size) {
		int f = frame(t);
		g.blit(RenderPipelines.GUI_TEXTURED, t.id(), x, y, 0, 0, size, size, f, f, t.w(), t.h(), 0xFFFFFFFF);
	}

	/** Shield entity textures are an atlas: show only the 12x22 front face. */
	private static void shieldFront(GuiGraphics g, Tex t, int x, int y, int size) {
		float k = t.w() / 64f;
		int w = Math.round(size * 12f / 22f);
		g.blit(RenderPipelines.GUI_TEXTURED, t.id(), x + (size - w) / 2, y, k, k, w, size, Math.round(12 * k), Math.round(22 * k), t.w(), t.h(), 0xFFFFFFFF);
	}

	/** Isometric cube: top face plus two shaded side faces. */
	private static void cube(GuiGraphics g, Tex top, Tex side, int x, int y, int size) {
		float a = size / 2f, b = size / 4f, h = size / 2f;
		float cx = x + size / 2f, y0 = y;
		face(g, top, new Matrix3x2f(a / 16, b / 16, -a / 16, b / 16, cx, y0), 0xFFFFFFFF);
		face(g, side, new Matrix3x2f(a / 16, b / 16, 0, h / 16, cx - a, y0 + b), 0xFFB4B4B4);
		face(g, side, new Matrix3x2f(a / 16, -b / 16, 0, h / 16, cx, y0 + 2 * b), 0xFFD8D8D8);
	}

	private static void face(GuiGraphics g, Tex t, Matrix3x2f m, int tint) {
		int f = frame(t);
		var pose = g.pose();
		pose.pushMatrix();
		pose.mul(m);
		g.blit(RenderPipelines.GUI_TEXTURED, t.id(), 0, 0, 0, 0, 16, 16, f, f, t.w(), t.h(), tint);
		pose.popMatrix();
	}
}
