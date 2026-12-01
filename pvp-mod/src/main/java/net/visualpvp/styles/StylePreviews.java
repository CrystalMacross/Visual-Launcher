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

	/** Draw the preview of {@code style} for {@code c} centred in the box. */
	public static void draw(GuiGraphics g, StyleCategory c, String style, int x, int y, int size) {
		Preview p = CACHE.computeIfAbsent(c.name() + "|" + style, k -> load(c, style));
		if (p.top() == null) {
			g.renderItem(new net.minecraft.world.item.ItemStack(c.icon), x + (size - 16) / 2, y + (size - 16) / 2);
			return;
		}
		if (c.isBlock()) cube(g, p.top(), p.side() != null ? p.side() : p.top(), x, y, size);
		else if (c == StyleCategory.SHIELD && p.top().w() >= 64) shieldFront(g, p.top(), x, y, size);
		else flat(g, p.top(), x, y, size);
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
