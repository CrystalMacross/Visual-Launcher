package net.cpvpessentials.gui;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import org.joml.Matrix3x2fStack;
import org.joml.Quaternionf;
import org.joml.Vector3f;
import org.jspecify.annotations.Nullable;

import com.mojang.blaze3d.platform.InputConstants;

import net.cpvpessentials.CpvpEssentials;
import net.cpvpessentials.config.CpvpConfig;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.client.renderer.entity.EndCrystalRenderer;
import net.minecraft.client.renderer.entity.state.EndCrystalRenderState;
import net.minecraft.client.resources.sounds.SimpleSoundInstance;
import net.minecraft.network.chat.Component;
import net.minecraft.sounds.SoundEvents;
import net.minecraft.world.entity.EntityTypes;

/**
 * The CPVP Essentials menu ("Obsidian" style, like the launcher): a matte dark window with an accent rim, the spinning end crystal as logo in the top left,
 * the modules on the left and the settings of the selected module on the right.
 */
public final class CpvpScreen extends Screen {
	private static final int HEADER_H = 52;
	private static final int FOOTER_H = 30;
	private static final int RADIUS = 10;
	private static final int ON_DOT = Ui.ACCENT;
	private static final int OFF_DOT = 0xFF3A3550;

	private final @Nullable Screen parent;
	private final List<Module> modules;
	private Module selected;

	// animation
	private final Map<Object, float[]> anims = new HashMap<>();
	private long lastNanos;
	private float dt;
	private float time;
	private float open;
	private float page = 1f;
	private float scroll;
	private float scrollTarget;
	/** How far the window is still slid down by the open animation (hit boxes are stored without it). */
	private int slide;
	/** Horizontal offset of the page while it slides in; added to the page's hit boxes. */
	private int hitDx;
	private int maxScroll;
	/** Height of the current page's description and settings, measured while drawing it. */
	private int pageContentH = -1;
	/** Animated window height: the window grows and shrinks to fit the page, so nothing is left empty. */
	private float fitH = -1f;

	// layout
	private int wx;
	private int wy;
	private int ww;
	private int wh;
	private int sideW;
	private int viewTop;
	private int viewBottom;
	/** Where the first setting row starts when the page is not scrolled. */
	private int rowsTop;
	/** Sidebar: height of one module entry, and how far the module list is scrolled (it scrolls in small windows). */
	private int entryH;
	private float sideScroll;
	private float sideScrollTarget;
	private int sideScrollPx;
	private int contentX;
	private int contentW;

	// interaction
	private final List<Hit> hits = new ArrayList<>();
	private Setting.@Nullable Slider dragging;
	private int dragX;
	private int dragW;

	private final EndCrystalRenderState crystal = new EndCrystalRenderState();
	private final Backdrop backdrop = new Backdrop();
	private double mouseX;
	private double mouseY;

	private record Hit(int x, int y, int w, int h, @Nullable Runnable click, Setting.@Nullable Slider slider) {
		boolean contains(double mx, double my) {
			return mx >= x && my >= y && mx < x + w && my < y + h;
		}
	}

	public CpvpScreen(@Nullable Screen parent) {
		super(Component.translatable("cpvpessentials.title"));
		this.parent = parent;
		this.modules = Modules.create();
		String last = CpvpConfig.get().lastPage;
		this.selected = modules.getFirst();
		for (Module m : modules) {
			if (m.id.equals(last)) {
				this.selected = m;
			}
		}
	}

	// ---- lifecycle --------------------------------------------------------------------------------

	@Override
	protected void init() {
		ww = Math.min(this.width - 16, 480);
		wx = (this.width - ww) / 2;
		fitHeight(true);
		// The sidebar is made wide enough for the longest module name (icon, gaps and the on/off dot take 49 px),
		// but never takes more than 40 % of the window, so very small windows shorten the names instead.
		int widest = 0;
		for (Module m : modules) {
			widest = Math.max(widest, this.font.width(m.name()));
		}
		int wanted = Math.max(widest + 51, ww >= 500 ? 166 : 0);
		sideW = Math.max(108, Math.min(wanted, ww * 2 / 5));
		contentX = wx + 8 + sideW + 14;
		contentW = wx + ww - 16 - contentX;
		scrollTarget = Math.min(scrollTarget, Math.max(0, maxScroll));
	}

	@Override
	public boolean isPauseScreen() {
		return false;
	}

	@Override
	public void onClose() {
		CpvpConfig.saveNow();
		this.minecraft.gui.setScreen(this.parent);
	}

	@Override
	public void removed() {
		CpvpConfig.saveNow();
	}

	/**
	 * The window is exactly as tall as it needs to be: enough for the module list (20 px per entry) or the
	 * current page, whichever is taller, and never taller than the screen (then the parts scroll).
	 */
	private void fitHeight(boolean snap) {
		int sideNeed = 8 + modules.size() * 22;
		int pageNeed = Math.max(0, pageContentH) + 33;
		int target = Math.min(this.height - 16, HEADER_H + FOOTER_H + 9 + Math.max(sideNeed, pageNeed));
		if (snap || fitH < 0f) {
			fitH = target;
		} else {
			fitH += (target - fitH) * (1f - (float) Math.exp(-16f * dt));
			if (Math.abs(target - fitH) < 0.5f) {
				fitH = target;
			}
		}
		wh = Math.round(fitH);
		wy = (this.height - wh) / 2;
	}

	// ---- animation helpers ------------------------------------------------------------------------

	/** Smoothly moves the value stored under {@code key} towards {@code target}; returns the new value. */
	private float anim(Object key, float target, float speed) {
		float[] v = anims.computeIfAbsent(key, k -> new float[] { target });
		v[0] += (target - v[0]) * (1f - (float) Math.exp(-speed * dt));
		if (Math.abs(target - v[0]) < 0.002f) {
			v[0] = target;
		}
		return v[0];
	}

	private float hover(Object key, boolean hovered) {
		return anim(key, hovered ? 1f : 0f, 16f);
	}

	private static boolean in(int mx, int my, int x, int y, int w, int h) {
		return mx >= x && my >= y && mx < x + w && my < y + h;
	}

	// ---- rendering --------------------------------------------------------------------------------

	@Override
	public void extractBackground(GuiGraphicsExtractor g) {
		if (this.minecraft.level == null) {
			this.extractPanorama(g);
		}
		this.extractBlurredBackground(g);
		float a = Math.max(0.35f, open);
		g.fillGradient(0, 0, this.width, this.height, Ui.withAlpha(0x07050D, (int) (185 * a)), Ui.withAlpha(0x0D0816, (int) (225 * a)));
		backdrop.render(g, this.width, this.height, time, dt, a, this.mouseX, this.mouseY);
		// darker corners keep the eye on the window
		g.fillGradient(0, 0, this.width, this.height / 4, Ui.withAlpha(0x05030A, (int) (90 * a)), 0);
		g.fillGradient(0, this.height * 3 / 4, this.width, this.height, 0, Ui.withAlpha(0x05030A, (int) (110 * a)));
		this.minecraft.gui.hud.extractDeferredSubtitles();
	}

	@Override
	public void extractRenderState(GuiGraphicsExtractor g) {
		int mouseX = g.mouseX();
		int mouseY = g.mouseY();
		this.mouseX += (mouseX - this.mouseX) * 0.08;
		this.mouseY += (mouseY - this.mouseY) * 0.08;
		long now = System.nanoTime();
		dt = lastNanos == 0L ? 0f : Math.min(0.1f, (now - lastNanos) / 1_000_000_000f);
		lastNanos = now;
		time += dt;
		fitHeight(pageContentH < 0);
		open += (1f - open) * (1f - (float) Math.exp(-10f * dt));
		if (open > 0.999f) {
			open = 1f;
		}
		page += (1f - page) * (1f - (float) Math.exp(-14f * dt));
		scroll += (scrollTarget - scroll) * (1f - (float) Math.exp(-18f * dt));
		if (Math.abs(scrollTarget - scroll) < 0.05f) {
			scroll = scrollTarget;
		}

		hits.clear();
		float a = open;
		slide = Math.round((1f - open) * 14f);

		Matrix3x2fStack pose = g.pose();
		pose.pushMatrix();
		pose.translate(0f, slide);
		drawWindow(g, a);
		drawHeader(g, mouseX, mouseY - slide, a, slide);
		drawSidebar(g, mouseX, mouseY - slide, a);
		drawPage(g, mouseX, mouseY - slide, a);
		drawFooter(g, mouseX, mouseY - slide, a);
		pose.popMatrix();

		super.extractRenderState(g);
	}

	private void drawWindow(GuiGraphicsExtractor g, float a) {
		// soft light behind the window; no glass, the window itself is matte
		Ui.glow(g, wx + ww / 2, wy, Math.max(260, ww), Ui.fade(0x388F5BFF, a));
		Ui.shadow(g, wx, wy, ww, wh, 22, Ui.fade(0xC0000000, a));

		Ui.round(g, wx, wy, ww, wh, RADIUS, Ui.fade(0xFA0D0A15, a));
		// header band and a faint highlight along the top
		// (a rounded box cut off by a scissor, so its top corners follow the window and its bottom stays straight)
		g.enableScissor(wx, wy, wx + ww, wy + HEADER_H - 1);
		Ui.round(g, wx, wy, ww, HEADER_H + 2 * RADIUS, RADIUS, Ui.fade(0x0AFFFFFF, a));
		g.disableScissor();
		Ui.outline(g, wx, wy, ww, wh, RADIUS, Ui.fade(0x1EFFFFFF, a));

		// accent rim: a static gradient line on the top edge with a little glow, as in the launcher
		int rimY = wy;
		int q1 = wx + ww / 4;
		int q2 = wx + ww / 2;
		int q3 = wx + ww * 3 / 4;
		Ui.glow(g, q2, rimY, Math.min(ww, 220), Ui.fade(0x50E24FE0, a));
		Ui.gradientH(g, wx + RADIUS, rimY, q1, rimY + 1, Ui.fade(0x008F5BFF, 0f), Ui.fade(Ui.ACCENT_2, a));
		Ui.gradientH(g, q1, rimY, q2, rimY + 1, Ui.fade(Ui.ACCENT_2, a), Ui.fade(Ui.ACCENT, a));
		Ui.gradientH(g, q2, rimY, q3, rimY + 1, Ui.fade(Ui.ACCENT, a), Ui.fade(Ui.ACCENT_3, a));
		Ui.gradientH(g, q3, rimY, wx + ww - RADIUS, rimY + 1, Ui.fade(Ui.ACCENT_3, a), Ui.fade(0x003FE0FF, 0f));

		int ly = wy + HEADER_H - 1;
		Ui.rect(g, wx + 1, ly, ww - 2, 1, Ui.fade(0x14FFFFFF, a));
	}

	private void drawHeader(GuiGraphicsExtractor g, int mx, int my, float a, int slide) {
		int tile = 36;
		int tx = wx + 10;
		int ty = wy + 8;
		float pulse = 0.5f + 0.5f * (float) Math.sin(time * 2.2f);

		// logo: glass tile with the spinning end crystal
		Ui.glow(g, tx + tile / 2, ty + tile / 2, 64, Ui.fade(0x90E24FE0, a * (0.35f + 0.3f * pulse)));
		Ui.round(g, tx, ty, tile, tile, 10, Ui.fade(0xFF15101F, a));
		Ui.outline(g, tx, ty, tile, tile, 10, Ui.fade(0x60F0A0FF, a));
		drawCrystal(g, tx, ty, tile, a, slide);

		// title
		int titleX = tx + tile + 11;
		Matrix3x2fStack pose = g.pose();
		pose.pushMatrix();
		pose.translate(titleX, ty + 5);
		pose.scale(1.5f, 1.5f);
		float shimmer = 0.5f + 0.5f * (float) Math.sin(time * 1.3f);
		int w = Ui.gradientText(g, this.font, "CPVP", 0, 0, Ui.fade(Ui.lerp(Ui.ACCENT, 0xFFFF8BF0, shimmer * 0.5f), a),
				Ui.fade(Ui.lerp(Ui.ACCENT_2, Ui.ACCENT_3, shimmer), a), true, false);
		Ui.text(g, this.font, Component.literal(" Essentials").withStyle(s -> s.withBold(true)), w, 0, Ui.fade(Ui.TEXT, a));
		pose.popMatrix();
		Ui.text(g, this.font, Component.translatable("cpvpessentials.subtitle", CpvpEssentials.VERSION), titleX, ty + 23, Ui.fade(Ui.TEXT_3, a));

		// close button
		int cs = 18;
		int cx = wx + ww - 12 - cs;
		int cy = wy + 17;
		float h = hover("close", in(mx, my, cx, cy, cs, cs));
		Ui.round(g, cx, cy, cs, cs, 5, Ui.fade(Ui.lerp(0x12FFFFFF, 0xFFE5354F, h), a));
		drawCross(g, cx + cs / 2f, cy + cs / 2f, Ui.fade(Ui.lerp(Ui.TEXT_2, Ui.TEXT, h), a));
		hits.add(new Hit(cx, cy, cs, cs, this::onClose, null));

		// "x / 7 active" pill
		int active = 0;
		for (Module m : modules) {
			if (m.isEnabled()) {
				active++;
			}
		}
		String label = Component.translatable("cpvpessentials.active", active, modules.size()).getString();
		int pw = this.font.width(label) + 22;
		int px = cx - 8 - pw;
		int py = cy + 1;
		if (px > titleX + 150) {
			Ui.round(g, px, py, pw, 16, 5, Ui.fade(0x0CFFFFFF, a));
			Ui.outline(g, px, py, pw, 16, 5, Ui.fade(0x16FFFFFF, a));
			Ui.glow(g, px + 9, py + 8, 16, Ui.fade(0x90E24FE0, a * pulse));
			Ui.circle(g, px + 6, py + 5, 6, Ui.fade(active > 0 ? ON_DOT : OFF_DOT, a));
			Ui.text(g, this.font, label, px + 15, py + 4, Ui.fade(Ui.TEXT_2, a));
		}
	}

	private void drawCross(GuiGraphicsExtractor g, float cx, float cy, int color) {
		Matrix3x2fStack pose = g.pose();
		for (int i = 0; i < 2; i++) {
			pose.pushMatrix();
			pose.translate(cx, cy);
			pose.rotate((float) (Math.PI / 4 + i * Math.PI / 2));
			g.fill(-4, 0, 5, 1, color);
			pose.popMatrix();
		}
	}

	/** The logo: a real end crystal model, rendered like the player in the inventory. */
	private void drawCrystal(GuiGraphicsExtractor g, int x, int y, int size, float a, int slide) {
		if (a < 0.55f) {
			return;
		}
		crystal.entityType = EntityTypes.END_CRYSTAL;
		crystal.ageInTicks = time * 20f;
		crystal.showsBottom = false;
		crystal.beamOffset = null;
		crystal.lightCoords = 0xF000F0;
		crystal.outlineColor = 0;
		crystal.boundingBoxWidth = 2f;
		crystal.boundingBoxHeight = 2f;
		// The model floats between 0.6 and 1.4 blocks above its origin; cancel that so the crystal stays in the
		// middle of the tile, and let it hover a little on our own terms instead.
		float tilt = (float) Math.toRadians(16);
		float centre = (2f + EndCrystalRenderer.getY(crystal.ageInTicks)) * (float) Math.cos(tilt);
		float hover = 0.06f * (float) Math.sin(time * 1.6f);
		Quaternionf rotation = new Quaternionf().rotateZ((float) Math.PI).rotateX(-tilt);
		// Picture-in-picture areas are not moved by the pose stack, so the open animation's slide is added here.
		g.entity(crystal, 15.5f, new Vector3f(0f, centre + hover, 0f), rotation, null,
				x + 1, y + 1 + slide, x + size - 1, y + size - 1 + slide);
	}

	private void drawSidebar(GuiGraphicsExtractor g, int mx, int my, float a) {
		int sx = wx + 8;
		int sy = wy + HEADER_H + 7;
		int sw = sideW;
		int sh = wh - HEADER_H - FOOTER_H - 9;
		Ui.round(g, sx, sy, sw, sh, 8, Ui.fade(0x70050409, a));
		Ui.outline(g, sx, sy, sw, sh, 8, Ui.fade(0x12FFFFFF, a));

		int n = modules.size();
		entryH = Math.max(16, Math.min(24, (sh - 8) / n - 2));
		// When the window is too small for all modules the list scrolls, always keeping the selected module in view
		// (the mouse wheel and the arrow keys move the selection).
		int listTop = sy + 4;
		int listBottom = sy + sh - 4;
		int viewH = listBottom - listTop;
		int maxSideScroll = Math.max(0, n * (entryH + 2) - 2 - viewH);
		int selTop = modules.indexOf(selected) * (entryH + 2);
		if (selTop < sideScrollTarget) {
			sideScrollTarget = selTop;
		} else if (selTop + entryH > sideScrollTarget + viewH) {
			sideScrollTarget = selTop + entryH - viewH;
		}
		sideScrollTarget = Math.max(0, Math.min(maxSideScroll, sideScrollTarget));
		sideScroll += (sideScrollTarget - sideScroll) * (1f - (float) Math.exp(-16f * dt));
		if (Math.abs(sideScrollTarget - sideScroll) < 0.05f) {
			sideScroll = sideScrollTarget;
		}
		sideScrollPx = Math.round(sideScroll);
		boolean scrolling = maxSideScroll > 0;
		if (scrolling) {
			g.enableScissor(sx, listTop, sx + sw, listBottom);
		}
		int ey = listTop - sideScrollPx;
		int ex = sx + 4;
		int ew = sw - 8;
		for (Module m : modules) {
			boolean sel = m == selected;
			int visibleTop = Math.max(ey, listTop);
			int visibleBottom = Math.min(ey + entryH, listBottom);
			boolean visible = visibleBottom > visibleTop;
			boolean hov = visible && in(mx, my, ex, visibleTop, ew, visibleBottom - visibleTop);
			float hs = hover(m, hov);
			float ss = anim(m.id + "#sel", sel ? 1f : 0f, 14f);
			if (ss > 0.01f) {
				Ui.round(g, ex, ey, ew, entryH, 6, Ui.fade(0x268F5BFF, a * ss));
				Ui.gradientH(g, ex + 3, ey, ex + ew - 3, ey + entryH, Ui.fade(0x24E24FE0, a * ss), Ui.fade(0x00E24FE0, 0f));
				Ui.outline(g, ex, ey, ew, entryH, 6, Ui.fade(0x38F0A0FF, a * ss));
				Ui.glow(g, ex - 1, ey + entryH / 2, 20, Ui.fade(0xA0E24FE0, a * ss));
				Ui.round(g, ex - 1, ey + 4, 2, entryH - 8, 1, Ui.fade(Ui.ACCENT, a * ss));
			}
			if (hs > 0.01f) {
				Ui.round(g, ex, ey, ew, entryH, 6, Ui.fade(0x0EFFFFFF, a * hs * (1f - ss)));
			}
			if (a > 0.5f) {
				int iy = ey + (entryH - 16) / 2;
				if (entryH < 20) {
					Matrix3x2fStack pose = g.pose();
					pose.pushMatrix();
					pose.translate(ex + 6, ey + (entryH - 12) / 2f);
					pose.scale(0.75f, 0.75f);
					g.item(m.icon(), 0, 0);
					pose.popMatrix();
				} else {
					g.item(m.icon(), ex + 5, iy);
				}
			}
			int textX = ex + 26;
			int dotX = ex + ew - 11;
			Component fullName = m.name();
			Component name = Ui.fit(this.font, fullName, dotX - 4 - textX);
			int color = sel ? Ui.TEXT : Ui.lerp(Ui.TEXT_2, Ui.TEXT, hs);
			Ui.text(g, this.font, name, textX, ey + (entryH - 8) / 2, Ui.fade(color, a));
			if (hov && name != fullName) {
				// only very small windows shorten the names: show the full one on hover
				g.setTooltipForNextFrame(this.font, fullName, mx, my + slide);
			}

			boolean on = m.isEnabled();
			float onT = anim(m.id + "#on", on ? 1f : 0f, 12f);
			int dy = ey + entryH / 2 - 3;
			if (onT > 0.01f) {
				Ui.glow(g, dotX + 3, dy + 3, 16, Ui.fade(0x903EE08F, a * onT));
			}
			Ui.circle(g, dotX, dy, 6, Ui.fade(Ui.lerp(OFF_DOT, ON_DOT, onT), a));

			Module target = m;
			if (visible) {
				hits.add(new Hit(ex, visibleTop, ew, visibleBottom - visibleTop, () -> select(target), null));
			}
			ey += entryH + 2;
		}
		if (scrolling) {
			g.disableScissor();
			// soft edges where the list runs out of view, and a thin scroll bar at the edge of the panel
			if (sideScrollPx > 0) {
				g.fillGradient(ex, listTop, ex + ew, listTop + 10, Ui.fade(0xE00C0914, a), 0);
			}
			if (sideScrollPx < maxSideScroll) {
				g.fillGradient(ex, listBottom - 10, ex + ew, listBottom, 0, Ui.fade(0xE00C0914, a));
			}
			int total = n * (entryH + 2) - 2;
			int barH = Math.max(12, viewH * viewH / total);
			int barY = listTop + Math.round((viewH - barH) * (sideScroll / maxSideScroll));
			Ui.round(g, sx + sw - 3, barY, 2, barH, 1, Ui.fade(0x50FFFFFF, a));
		}
	}

	private void drawPage(GuiGraphicsExtractor g, int mx, int my, float a) {
		Module m = selected;
		int cx = contentX;
		int cw = contentW;
		int cy = wy + HEADER_H + 10;
		int bottom = wy + wh - FOOTER_H - 4;
		float pa = a * page;
		int off = Math.round((1f - page) * 12f);
		hitDx = off;
		mx -= off;

		Matrix3x2fStack pose = g.pose();
		pose.pushMatrix();
		pose.translate(off, 0f);

		// module header: icon, name, master switch
		if (a > 0.5f) {
			pose.pushMatrix();
			pose.translate(cx, cy);
			pose.scale(1.25f, 1.25f);
			g.item(m.icon(), 0, 0);
			pose.popMatrix();
		}
		int swW = 32;
		int swH = 16;
		int swX = cx + cw - swW;
		int swY = cy + 2;
		boolean on = m.isEnabled();

		// The title is drawn large when there is room. In small windows it shrinks first; if it still does not fit,
		// the ON/OFF label next to the switch makes way for it (the switch itself still shows the state).
		Component title = m.name().copy().withStyle(s -> s.withBold(true));
		int titleX = cx + 28;
		int titleW = Math.max(1, this.font.width(title));
		int stateW = Math.max(this.font.width(Component.translatable("cpvpessentials.on")),
				this.font.width(Component.translatable("cpvpessentials.off")));
		int roomWithState = swX - 15 - stateW - titleX;
		boolean showState = titleW <= roomWithState;
		int room = showState ? roomWithState : swX - 8 - titleX;
		float titleScale = Math.max(1f, Math.min(1.4f, room / (float) titleW));
		pose.pushMatrix();
		pose.translate(titleX, cy + 3 + (1.4f - titleScale) * 4f);
		pose.scale(titleScale, titleScale);
		Ui.text(g, this.font, Ui.fit(this.font, title, room), 0, 0, Ui.fade(Ui.TEXT, pa));
		pose.popMatrix();

		drawSwitch(g, swX, swY, swW, swH, on, m.id + "#master", pa, in(mx, my, swX - 4, swY - 4, swW + 8, swH + 8));
		if (showState) {
			Component state = Component.translatable(on ? "cpvpessentials.on" : "cpvpessentials.off");
			Ui.textRight(g, this.font, state.getString(), swX - 7, swY + 4, Ui.fade(on ? Ui.ACCENT : Ui.TEXT_3, pa));
		}
		hits.add(new Hit(swX - 4 + hitDx, swY - 4, swW + 8, swH + 8, () -> toggleModule(m), null));

		// Description and settings scroll together below the title row, so long texts never get cut off.
		viewTop = cy + 24;
		viewBottom = bottom;
		g.enableScissor(cx - 6, viewTop, cx + cw + 8, viewBottom);
		int y = viewTop + 1 - Math.round(scroll);
		y += Ui.wrapped(g, this.font, m.description(), cx, y, cw, Ui.fade(Ui.TEXT_2, pa), Integer.MAX_VALUE);
		int sepY = y + 5;
		Ui.gradientH(g, cx, sepY, cx + cw / 3, sepY + 1, Ui.fade(0x90E24FE0, pa), Ui.fade(0x24FFFFFF, pa));
		Ui.gradientH(g, cx + cw / 3, sepY, cx + cw, sepY + 1, Ui.fade(0x24FFFFFF, pa), Ui.fade(0x00FFFFFF, 0f));
		y = sepY + 7;
		rowsTop = y + Math.round(scroll);
		float sa = pa * (on ? 1f : 0.55f);
		boolean any = false;
		for (Setting s : m.settings) {
			if (!s.visible.getAsBoolean()) {
				continue;
			}
			any = true;
			y += drawSetting(g, s, cx, y, cw, mx, my, sa);
		}
		if (!any) {
			Ui.text(g, this.font, Component.translatable("cpvpessentials.no_settings"), cx, y + 6, Ui.fade(Ui.TEXT_3, pa));
		}
		int total = y + Math.round(scroll) - viewTop;
		pageContentH = total;
		g.disableScissor();
		int viewH = viewBottom - viewTop;
		maxScroll = Math.max(0, total - viewH + 4);
		if (scrollTarget > maxScroll) {
			scrollTarget = maxScroll;
		}
		if (maxScroll > 0) {
			int barH = Math.max(18, viewH * viewH / Math.max(1, total));
			int barY = viewTop + Math.round((viewH - barH) * (scroll / maxScroll));
			Ui.round(g, cx + cw + 5, barY, 3, barH, 1, Ui.fade(0x50FFFFFF, pa));
			// soft edges where the content runs out of view
			if (scroll > 1) {
				g.fillGradient(cx - 6, viewTop, cx + cw + 4, viewTop + 10, Ui.fade(0xD00F0B19, pa), 0);
			}
			if (scroll < maxScroll - 1) {
				g.fillGradient(cx - 6, viewBottom - 14, cx + cw + 4, viewBottom, 0, Ui.fade(0xD00F0B19, pa));
			}
		}
		pose.popMatrix();
		hitDx = 0;
	}

	/** Draws one setting row and returns its height. */
	private int drawSetting(GuiGraphicsExtractor g, Setting s, int x, int y, int w, int mx, int my, float a) {
		boolean inView = my >= viewTop && my < viewBottom;
		if (s instanceof Setting.Toggle t) {
			// long labels wrap onto a second (or third) line in narrow windows instead of being cut off
			int labelW = w - 40;
			int lines = Math.max(1, Math.min(3, this.font.split(s.label(), labelW).size()));
			int h = lines == 1 ? 20 : 10 + lines * 10;
			boolean hov = inView && in(mx, my, x - 4, y, w + 8, h);
			float hs = hover(s, hov);
			Ui.round(g, x - 4, y, w + 8, h, 6, Ui.fade(0x0CFFFFFF, a * hs));
			Ui.outline(g, x - 4, y, w + 8, h, 6, Ui.fade(0x14FFFFFF, a * hs));
			Ui.wrapped(g, this.font, s.label(), x, y + (h - lines * 10 + 2) / 2, labelW, Ui.fade(Ui.TEXT, a), 3);
			drawSwitch(g, x + w - 26, y + (h - 12) / 2, 26, 12, t.getter.get(), s, a, hov);
			addHit(x - 4, y, w + 8, h, () -> t.setter.set(!t.getter.get()), null);
			return h + 2;
		}
		if (s instanceof Setting.Slider sl) {
			String value = sl.format.apply(sl.getter.getAsInt());
			// room for the widest value, so the label does not jump between one and two lines while dragging
			int valueW = Math.max(this.font.width(value),
					Math.max(this.font.width(sl.format.apply(sl.min)), this.font.width(sl.format.apply(sl.max))));
			int labelW = w - valueW - 10;
			int extra = Math.min(2, this.font.split(s.label(), labelW).size()) > 1 ? 10 : 0;
			int h = 28 + extra;
			boolean hov = inView && in(mx, my, x - 4, y, w + 8, h);
			boolean active = dragging == sl;
			float hs = hover(s, hov || active);
			Ui.round(g, x - 4, y, w + 8, h, 6, Ui.fade(0x0CFFFFFF, a * hs));
			Ui.outline(g, x - 4, y, w + 8, h, 6, Ui.fade(0x14FFFFFF, a * hs));
			Ui.wrapped(g, this.font, s.label(), x, y + 3, labelW, Ui.fade(Ui.TEXT, a), 2);
			Ui.textRight(g, this.font, value, x + w, y + 3, Ui.fade(Ui.lerp(Ui.TEXT_2, Ui.ACCENT, 0.6f + 0.4f * hs), a));

			int ty = y + 17 + extra;
			float f = anim(s.key + "#fill", sl.fraction(), active ? 40f : 18f);
			int fillW = Math.round(f * w);
			Ui.round(g, x, ty, w, 4, 2, Ui.fade(0x1CFFFFFF, a));
			if (fillW > 0) {
				Ui.pill(g, x, ty, Math.max(4, fillW), 4, Ui.fade(Ui.ACCENT_2, a), Ui.fade(Ui.ACCENT, a));
			}
			int knob = 10;
			int kx = x + fillW - knob / 2;
			Ui.glow(g, kx + knob / 2, ty + 2, 28, Ui.fade(0x90E24FE0, a * (0.35f + 0.65f * hs)));
			Ui.circle(g, kx, ty + 2 - knob / 2, knob, Ui.fade(0xFFFFFFFF, a));
			addHit(x - 4, y + 9 + extra, w + 8, 18, null, sl);
			return h + 2;
		}
		if (s instanceof Setting.ColorPick cp) {
			int h = 38;
			int current = cp.getter.getAsInt() & 0xFFFFFF;
			String hex = String.format("#%06X", current);
			Ui.text(g, this.font, Ui.fit(this.font, s.label(), w - this.font.width(hex) - 10), x, y + 5, Ui.fade(Ui.TEXT, a));
			Ui.textRight(g, this.font, hex, x + w, y + 5, Ui.fade(Ui.TEXT_3, a));
			int size = 14;
			int gap = Math.max(4, Math.min(9, (w - cp.presets.length * size) / Math.max(1, cp.presets.length - 1)));
			int sx = x + 1;
			int sy = y + 19;
			for (int i = 0; i < cp.presets.length; i++) {
				int rgb = cp.presets[i];
				boolean chosen = rgb == current;
				boolean hov = inView && in(mx, my, sx - 2, sy - 2, size + 4, size + 4);
				float hs = hover(s.key + "#" + i, hov);
				float cs = anim(s.key + "#c" + i, chosen ? 1f : 0f, 14f);
				if (cs > 0.01f) {
					Ui.glow(g, sx + size / 2, sy + size / 2, 30, Ui.fade(0xFF000000 | rgb, a * 0.55f * cs));
					Ui.circle(g, sx - 2, sy - 2, size + 4, Ui.fade(0xFFFFFFFF, a * cs));
					Ui.circle(g, sx - 1, sy - 1, size + 2, Ui.fade(0xFF0F0B19, a * cs));
				}
				int grow = Math.round(hs * 2f);
				Ui.circle(g, sx - grow / 2, sy - grow / 2, size + grow, Ui.fade(0xFF000000 | rgb, a));
				int value = rgb;
				addHit(sx - 2, sy - 2, size + 4, size + 4, () -> cp.setter.accept(value), null);
				sx += size + gap;
			}
			return h + 2;
		}
		if (s instanceof Setting.Button b) {
			int h = 22;
			Component label = s.label();
			int bw = this.font.width(label) + 22;
			boolean hov = inView && in(mx, my, x, y + 2, bw, 18);
			float hs = hover(s, hov);
			Ui.round(g, x, y + 2, bw, 18, 5, Ui.fade(Ui.lerp(0x10FFFFFF, 0x30E24FE0, hs), a));
			Ui.outline(g, x, y + 2, bw, 18, 5, Ui.fade(Ui.lerp(0x22FFFFFF, 0x80F0A0FF, hs), a));
			Ui.textCentered(g, this.font, label, x + bw / 2, y + 7, Ui.fade(Ui.TEXT, a));
			addHit(x, y + 2, bw, 18, b.action, null);
			return h + 2;
		}
		if (s instanceof Setting.Info info) {
			Component text = info.text();
			int textH = Ui.wrappedHeight(this.font, text, w - 18, Integer.MAX_VALUE);
			int h = textH + 12;
			Ui.round(g, x, y + 2, w, h, 6, Ui.fade(0x103FE0FF, a));
			Ui.outline(g, x, y + 2, w, h, 6, Ui.fade(0x283FE0FF, a));
			Ui.round(g, x, y + 5, 2, h - 6, 1, Ui.fade(Ui.ACCENT_3, a));
			Ui.wrapped(g, this.font, text, x + 10, y + 8, w - 18, Ui.fade(Ui.TEXT_2, a), Integer.MAX_VALUE);
			return h + 8;
		}
		return 0;
	}

	private void addHit(int x, int y, int w, int h, @Nullable Runnable click, Setting.@Nullable Slider slider) {
		// only the part inside the scrollable area can be clicked
		int top = Math.max(y, viewTop);
		int bottom = Math.min(y + h, viewBottom);
		if (bottom > top) {
			hits.add(new Hit(x + hitDx, top, w, bottom - top, click, slider));
		}
	}

	/** Pill switch; animated knob, gradient when on. */
	private void drawSwitch(GuiGraphicsExtractor g, int x, int y, int w, int h, boolean on, Object key, float a, boolean hovered) {
		float t = anim(key + "#switch", on ? 1f : 0f, 15f);
		float hs = hover(key + "#swhover", hovered);
		if (t < 1f) {
			Ui.round(g, x, y, w, h, h / 2, Ui.fade(Ui.lerp(0xFF221D33, 0xFF2D2742, hs), a));
		}
		if (t > 0f) {
			Ui.glow(g, x + w / 2, y + h / 2, w + 18, Ui.fade(0x70E24FE0, a * t * (0.5f + 0.5f * hs)));
			Ui.pill(g, x, y, w, h, Ui.fade(Ui.ACCENT_2, a * t), Ui.fade(Ui.ACCENT, a * t));
		}
		int k = h - 4;
		int kx = x + 2 + Math.round((w - h) * t);
		Ui.circle(g, kx, y + 2, k, Ui.fade(Ui.lerp(0xFFB9B2D3, 0xFFFFFFFF, t), a));
	}

	private void drawFooter(GuiGraphicsExtractor g, int mx, int my, float a) {
		int fy = wy + wh - FOOTER_H;
		Ui.rect(g, wx + 1, fy, ww - 2, 1, Ui.fade(0x12FFFFFF, a));
		g.enableScissor(wx, fy + 1, wx + ww, wy + wh);
		Ui.round(g, wx, fy - 2 * RADIUS, ww, FOOTER_H + 2 * RADIUS, RADIUS, Ui.fade(0x40000000, a));
		g.disableScissor();

		// "Done" button
		Component done = Component.translatable("cpvpessentials.button.done");
		int dw = this.font.width(done) + 28;
		int dh = 18;
		int dx = wx + ww - 12 - dw;
		int dy = fy + (FOOTER_H - dh) / 2;
		float hd = hover("done", in(mx, my, dx, dy, dw, dh));
		Ui.glow(g, dx + dw / 2, dy + dh / 2, dw + 30, Ui.fade(0x80E24FE0, a * (0.3f + 0.7f * hd)));
		int left = Ui.fade(Ui.lerp(Ui.ACCENT_2, 0xFFA27BFF, hd), a);
		int right = Ui.fade(Ui.lerp(Ui.ACCENT, 0xFFF07BEF, hd), a);
		Ui.round(g, dx, dy, 10, dh, 5, left);
		Ui.round(g, dx + dw - 10, dy, 10, dh, 5, right);
		Ui.gradientH(g, dx + 5, dy, dx + dw - 5, dy + dh, left, right);
		Ui.rect(g, dx + 5, dy, dw - 10, 1, Ui.fade(0x40FFFFFF, a));
		Ui.textCentered(g, this.font, done.copy().withStyle(s -> s.withBold(true)), dx + dw / 2, dy + 5, Ui.fade(0xFFFFFFFF, a));
		hits.add(new Hit(dx, dy, dw, dh, this::onClose, null));

		// "Reset module" button
		Component reset = Component.translatable("cpvpessentials.button.reset");
		int rw = this.font.width(reset) + 20;
		int rx = dx - 8 - rw;
		float hr = hover("reset", in(mx, my, rx, dy, rw, dh));
		Ui.round(g, rx, dy, rw, dh, 5, Ui.fade(Ui.lerp(0x0EFFFFFF, 0x22FFFFFF, hr), a));
		Ui.outline(g, rx, dy, rw, dh, 5, Ui.fade(0x1EFFFFFF, a));
		Ui.textCentered(g, this.font, reset, rx + rw / 2, dy + 5, Ui.fade(Ui.lerp(Ui.TEXT_2, Ui.TEXT, hr), a));
		hits.add(new Hit(rx, dy, rw, dh, this::resetModule, null));

		// key hint
		int hintMax = rx - 12 - (wx + 14);
		if (hintMax > 40) {
			KeyMapping key = CpvpEssentials.openKey();
			Component keyName = key != null ? key.getTranslatedKeyMessage() : Component.literal("Right Shift");
			Component hint = Component.translatable("cpvpessentials.footer.hint", keyName);
			if (this.font.width(hint) > hintMax) {
				hint = Component.translatable("cpvpessentials.footer.hint_short", keyName);
			}
			if (this.font.width(hint) <= hintMax) {
				Ui.text(g, this.font, hint, wx + 14, dy + 5, Ui.fade(Ui.TEXT_3, a));
			}
		}
	}

	// ---- actions ----------------------------------------------------------------------------------

	private void select(Module m) {
		if (m != selected) {
			selected = m;
			page = 0f;
			scroll = 0f;
			scrollTarget = 0f;
			dragging = null;
			CpvpConfig.get().lastPage = m.id;
			CpvpConfig.markDirty();
		}
	}

	private void toggleModule(Module m) {
		m.setEnabled.set(!m.isEnabled());
	}

	private void resetModule() {
		selected.reset.accept(CpvpConfig.get(), new CpvpConfig());
		CpvpConfig.markDirty();
	}

	private void playClick() {
		this.minecraft.getSoundManager().play(SimpleSoundInstance.forUI(SoundEvents.UI_BUTTON_CLICK));
	}

	private void updateDrag(double mouseX) {
		Setting.Slider s = dragging;
		if (s != null && dragW > 0) {
			s.setFraction((float) ((mouseX - dragX) / dragW));
		}
	}

	// ---- input ------------------------------------------------------------------------------------

	@Override
	public boolean mouseClicked(MouseButtonEvent event, boolean doubleClick) {
		if (event.button() == InputConstants.MOUSE_BUTTON_LEFT) {
			for (int i = hits.size() - 1; i >= 0; i--) {
				Hit hit = hits.get(i);
				if (hit.contains(event.x(), event.y() - slide)) {
					if (hit.slider() != null) {
						dragging = hit.slider();
						dragX = hit.x() + 4;
						dragW = hit.w() - 8;
						updateDrag(event.x());
					} else if (hit.click() != null) {
						hit.click().run();
						playClick();
					}
					return true;
				}
			}
		}
		return super.mouseClicked(event, doubleClick);
	}

	@Override
	public boolean mouseDragged(MouseButtonEvent event, double dx, double dy) {
		if (dragging != null) {
			updateDrag(event.x());
			return true;
		}
		return super.mouseDragged(event, dx, dy);
	}

	@Override
	public boolean mouseReleased(MouseButtonEvent event) {
		if (dragging != null) {
			dragging = null;
			return true;
		}
		return super.mouseReleased(event);
	}

	@Override
	public boolean mouseScrolled(double mouseX, double mouseY, double scrollX, double scrollY) {
		double my = mouseY - slide;
		if (mouseX >= contentX - 6 && mouseX < contentX + contentW + 8 && my >= viewTop && my < viewBottom && maxScroll > 0) {
			scrollTarget = (float) Math.max(0, Math.min(maxScroll, scrollTarget - scrollY * 20));
			return true;
		}
		if (mouseX >= wx + 8 && mouseX < wx + 8 + sideW && my >= wy + HEADER_H && my < wy + wh - FOOTER_H) {
			step(scrollY > 0 ? -1 : 1);
			return true;
		}
		return super.mouseScrolled(mouseX, mouseY, scrollX, scrollY);
	}

	private void step(int direction) {
		int index = modules.indexOf(selected);
		int next = Math.floorMod(index + direction, modules.size());
		select(modules.get(next));
	}

	@Override
	public boolean keyPressed(KeyEvent event) {
		int key = event.key();
		if (key == InputConstants.KEY_DOWN || key == InputConstants.KEY_S) {
			step(1);
			return true;
		}
		if (key == InputConstants.KEY_UP || key == InputConstants.KEY_W) {
			step(-1);
			return true;
		}
		if (key == InputConstants.KEY_RETURN || key == InputConstants.KEY_NUMPADENTER || key == InputConstants.KEY_SPACE) {
			toggleModule(selected);
			playClick();
			return true;
		}
		if (CpvpEssentials.openKey() != null && CpvpEssentials.openKey().matches(event)) {
			onClose();
			return true;
		}
		return super.keyPressed(event);
	}
}
