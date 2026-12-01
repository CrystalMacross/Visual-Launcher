package net.visualpvp.gui;

import net.minecraft.SharedConstants;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.gui.screens.multiplayer.JoinMultiplayerScreen;
import net.minecraft.client.gui.screens.multiplayer.SafetyScreen;
import net.minecraft.client.gui.screens.options.OptionsScreen;
import net.minecraft.client.gui.screens.worldselection.SelectWorldScreen;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.client.resources.sounds.SimpleSoundInstance;
import net.minecraft.network.chat.Component;
import net.minecraft.sounds.SoundEvents;
import net.visualpvp.VisualPvP;
import net.visualpvp.modules.visual.MainMenuModule;
import net.visualpvp.util.FrameTimer;
import net.visualpvp.util.Render2D;

import java.util.ArrayList;
import java.util.List;
import java.util.Random;

/** Client styled title screen. Uses the vanilla panorama under a tinted gradient. */
public class MainMenuScreen extends Screen {
	/** Set by the "Vanilla Menu" button: stop replacing the title screen for this session. */
	public static boolean showVanilla;

	private record Btn(String label, String icon, Runnable action) {}

	private final List<Btn> buttons = new ArrayList<>();
	private final float[] hover = new float[8];
	private final FrameTimer timer = new FrameTimer();
	private final float[][] particles = new float[60][4];
	private float fade;

	public MainMenuScreen() {
		super(Component.translatable("narrator.screen.title"));
		Random r = new Random();
		for (float[] p : particles) {
			p[0] = r.nextFloat();
			p[1] = r.nextFloat();
			p[2] = 0.01f + r.nextFloat() * 0.03f; // speed
			p[3] = 0.5f + r.nextFloat() * 1.5f; // size
		}
	}

	@Override
	protected void init() {
		buttons.clear();
		buttons.add(new Btn("Singleplayer", "◆", () -> minecraft.setScreen(new SelectWorldScreen(this))));
		buttons.add(new Btn("Multiplayer", "◈", () -> minecraft.setScreen(minecraft.options.skipMultiplayerWarning ? new JoinMultiplayerScreen(this) : new SafetyScreen(this))));
		buttons.add(new Btn("Client Mods", "★", () -> minecraft.setScreen(new ClickGuiScreen(this))));
		buttons.add(new Btn("Options", "⚙", () -> minecraft.setScreen(new OptionsScreen(this, minecraft.options))));
		buttons.add(new Btn("Vanilla Menu", "↺", () -> { showVanilla = true; minecraft.setScreen(new TitleScreen(false)); }));
		buttons.add(new Btn("Quit Game", "✕", () -> minecraft.stop()));
	}

	@Override
	public boolean shouldCloseOnEsc() { return false; }

	private boolean compact() { return height < 300; }
	private int buttonH() { return compact() ? 18 : 22; }
	private int buttonGap() { return compact() ? 3 : 5; }

	/** Vertically centre logo + buttons, keeping clear of the footer. */
	private int logoY() {
		int total = 44 + buttons.size() * (buttonH() + buttonGap()) + 16;
		return Math.max(20, (height - total) / 2 + 12);
	}

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float delta) {
		renderPanorama(g, delta);
		int a = VisualPvP.accent(), b = VisualPvP.accent2();
		g.fillGradient(0, 0, width, height, Render2D.withAlpha(Render2D.lerpColor(a, 0xFF000000, 0.55f), 0xB0), Render2D.withAlpha(Render2D.lerpColor(b, 0xFF000000, 0.7f), 0xD8));
		g.fillGradient(0, height / 2, width, height, 0x00000000, 0x90000000);
	}

	@Override
	public void render(GuiGraphics g, int mouseX, int mouseY, float delta) {
		float dt = timer.tick();
		fade = Render2D.approach(fade, 1f, 4f, dt);

		if (VisualPvP.get(MainMenuModule.class).particles.on()) {
			for (float[] p : particles) {
				p[1] -= p[2] * dt;
				if (p[1] < -0.02f) { p[1] = 1.02f; p[0] = (float) Math.random(); }
				int x = Math.round(p[0] * width), y = Math.round(p[1] * height);
				int s = Math.max(1, Math.round(p[3]));
				Render2D.rect(g, x, y, s, s, Render2D.withAlpha(0xFFFFFF, (int) (90 * fade * (0.4f + p[3] / 3f))));
			}
		}

		// logo
		int cy = logoY();
		var pose = g.pose();
		pose.pushMatrix();
		pose.translate(width / 2f, cy);
		pose.scale(3f, 3f);
		String l1 = "VISUAL";
		int w1 = font.width(l1);
		Render2D.text(g, l1, -w1 / 2, -6, Render2D.alpha(0xFFFFFFFF, fade), true);
		pose.popMatrix();
		Render2D.gradientH(g, width / 2 - 40, cy + 22, 80, 2, VisualPvP.accent(), VisualPvP.accent2());
		Render2D.centered(g, "P V P   C L I E N T", width / 2, cy + 28, Render2D.alpha(0xFFD0D0E0, fade), true);

		// buttons
		int bw = 170, bh = buttonH(), gap = buttonGap();
		int by = cy + 44;
		for (int i = 0; i < buttons.size(); i++) {
			Btn b = buttons.get(i);
			int bx = width / 2 - bw / 2, y = by + i * (bh + gap);
			boolean hov = Render2D.hover(mouseX, mouseY, bx, y, bw, bh);
			hover[i] = Render2D.approach(hover[i], hov ? 1f : 0f, 14f, dt);
			int bg = Render2D.lerpColor(0x90101018, Render2D.withAlpha(VisualPvP.accent(), 0xD0), hover[i]);
			Render2D.rounded(g, bx, y, bw, bh, 6, Render2D.alpha(bg, fade));
			Render2D.roundedOutline(g, bx, y, bw, bh, 6, Render2D.alpha(0x30FFFFFF, fade));
			int shift = Math.round(hover[i] * 4);
			Render2D.text(g, b.icon(), bx + 10 + shift, y + (bh - 8) / 2, Render2D.alpha(Render2D.lerpColor(VisualPvP.accent(), 0xFFFFFFFF, hover[i]), fade), false);
			Render2D.text(g, b.label(), bx + 26 + shift, y + (bh - 8) / 2, Render2D.alpha(0xFFFFFFFF, fade), false);
		}

		Render2D.text(g, "Minecraft " + SharedConstants.getCurrentVersion().name() + " · Fabric · " + VisualPvP.NAME, 4, height - 12, 0xA0FFFFFF, true);
		String copy = "Copyright Mojang AB. Do not distribute!";
		Render2D.text(g, copy, width - font.width(copy) - 4, height - 12, 0xA0FFFFFF, true);
	}

	@Override
	public boolean mouseClicked(MouseButtonEvent event, boolean doubleClick) {
		if (event.button() != 0) return false;
		int cy = logoY();
		int bw = 170, bh = buttonH(), gap = buttonGap();
		int by = cy + 44;
		for (int i = 0; i < buttons.size(); i++) {
			int bx = width / 2 - bw / 2, y = by + i * (bh + gap);
			if (Render2D.hover(event.x(), event.y(), bx, y, bw, bh)) {
				minecraft.getSoundManager().play(SimpleSoundInstance.forUI(SoundEvents.UI_BUTTON_CLICK, 1f));
				buttons.get(i).action().run();
				return true;
			}
		}
		return false;
	}
}
