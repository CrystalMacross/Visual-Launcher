package net.visualpvp.gui;

import net.minecraft.SharedConstants;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.gui.screens.multiplayer.JoinMultiplayerScreen;
import net.minecraft.client.gui.screens.multiplayer.SafetyScreen;
import net.minecraft.client.gui.screens.options.OptionsScreen;
import net.minecraft.client.gui.screens.worldselection.SelectWorldScreen;
import net.minecraft.client.resources.sounds.SimpleSoundInstance;
import net.minecraft.network.chat.Component;
import net.minecraft.sounds.SoundEvents;
import net.visualpvp.VisualPvP;
import net.visualpvp.module.Module;
import net.visualpvp.modules.visual.MainMenuModule;
import net.visualpvp.ui.*;

import java.util.Random;

/** Client title screen: launcher-style layout over the vanilla panorama. */
public class MainMenuScreen extends UiScreen {
	/** Set by the "Vanilla menu" button: stop replacing the title screen for this session. */
	public static boolean showVanilla;

	private record Key(Object a, Object b) {}

	private final float[][] particles = new float[48][4];
	private final long opened = System.currentTimeMillis();

	public MainMenuScreen() {
		super(Component.translatable("narrator.screen.title"));
		Random r = new Random();
		for (float[] p : particles) {
			p[0] = r.nextFloat();
			p[1] = r.nextFloat();
			p[2] = 0.006f + r.nextFloat() * 0.018f;
			p[3] = 0.4f + r.nextFloat();
		}
	}

	@Override
	protected float entranceScale() { return 1f; }

	@Override
	public boolean shouldCloseOnEsc() { return false; }

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float delta) {
		renderPanorama(g, delta);
		Draw.gradientV(g, 0, 0, width, height, 0xB0060709, 0xE6060709);
		Draw.fadeRight(g, 0, 0, Math.round(width * 0.7f), height, 0xC0060709);
		int big = Math.max(width, height);
		Draw.glow(g, Math.round(width * 0.12f), Math.round(height * 0.18f), Math.round(big * 0.55f), Theme.accent(0x22));
		Draw.glow(g, Math.round(width * 0.95f), Math.round(height * 1.05f), Math.round(big * 0.5f), Colors.withAlpha(Theme.accent2(), 0x18));
	}

	/** Staggered entrance: 0..1 for the element with the given order. */
	private float stagger(int order) {
		if (!Theme.animations()) return 1f;
		float t = (System.currentTimeMillis() - opened) / 1000f - order * 0.05f;
		t = Math.max(0f, Math.min(1f, t / 0.45f));
		return 1f - (1f - t) * (1f - t) * (1f - t);
	}

	@Override
	protected void build(Ui ui) {
		GuiGraphics g = ui.g;
		particles(ui);

		boolean narrow = width < 380;
		boolean compact = height < 300;
		int colW = Math.min(220, width - 32);
		int x = narrow ? (width - colW) / 2 : Math.max(24, Math.round(width * 0.08f));
		int btnH = compact ? 24 : 28, gap = compact ? 6 : 8;
		Type headline = compact ? Type.TITLE : Type.DISPLAY;
		int titleH = 12 + Math.round(headline.cap()) + (compact ? 8 : 12) + 8;
		int total = 30 + titleH + 8 + 2 * btnH + gap + 12 + 2 * (btnH + 2);
		int y = Math.max(14, (height - total) / 2 - 4);

		// brand row
		float a0 = stagger(0);
		int dy = Math.round((1 - a0) * 8);
		Widgets.logo(g, x, y + dy, 20);
		Type.LABEL.draw(g, VisualPvP.NAME, x + 28, y + 6 + dy, Colors.fade(Theme.TEXT, a0));
		Widgets.badge(g, x + 34 + Math.round(Type.LABEL.width(VisualPvP.NAME)), y + 4 + dy,
			SharedConstants.getCurrentVersion().name(), Theme.accent());
		y += 30;

		// headline
		float a1 = stagger(1);
		dy = Math.round((1 - a1) * 10);
		Type.CAPTION.draw(g, "PVP CLIENT", x, y + dy, Colors.fade(Theme.accent(), a1));
		headline.draw(g, "Play sharper.", x - 1, y + 12 + dy, Colors.fade(Theme.TEXT, a1));
		int sub = y + 12 + Math.round(headline.cap()) + (compact ? 8 : 12) + dy;
		long active = VisualPvP.modules().all().stream().filter(Module::isEnabled).count();
		Type.BODY.draw(g, Type.BODY.ellipsize(active + " mods active  ·  Right Shift opens the menu", colW + 60), x, sub, Colors.fade(Theme.TEXT_2, a1));
		y += titleH + 8;

		// primary actions
		y = action(ui, 2, x, y, colW, btnH, Icon.GAMEPAD, "Singleplayer", Widgets.Variant.PRIMARY,
			() -> minecraft.setScreen(new SelectWorldScreen(this))) + gap;
		y = action(ui, 3, x, y, colW, btnH, Icon.GLOBE, "Multiplayer", Widgets.Variant.SECONDARY,
			() -> minecraft.setScreen(minecraft.options.skipMultiplayerWarning ? new JoinMultiplayerScreen(this) : new SafetyScreen(this))) + 12;

		// secondary list
		Draw.hline(g, x, y - 6, colW, Colors.fade(Theme.DIVIDER, stagger(4)));
		y = listItem(ui, 5, x, y, colW, btnH, Icon.SPARKLES, "Client mods", () -> minecraft.setScreen(new ClickGuiScreen(this)));
		listItem(ui, 6, x, y, colW, btnH, Icon.SETTINGS, "Options", () -> minecraft.setScreen(new OptionsScreen(this, minecraft.options)));

		// window controls, top right
		int ty = 10 - Math.round((1 - stagger(7)) * 6);
		Widgets.button(ui, "quit", width - 10 - 58, ty, 58, 22, Icon.POWER, "Quit", Widgets.Variant.DANGER, () -> minecraft.stop());
		Widgets.button(ui, "vanilla", width - 10 - 58 - 4 - 100, ty, 100, 22, Icon.APP_WINDOW, "Vanilla menu", Widgets.Variant.GHOST, () -> {
			showVanilla = true;
			minecraft.setScreen(new TitleScreen(false));
		});

		// footer
		Type.CAPTION.draw(g, "Minecraft " + SharedConstants.getCurrentVersion().name() + "  ·  Fabric", 10, height - 14, Theme.TEXT_3);
		Type.CAPTION.right(g, "Copyright Mojang AB. Do not distribute!", width - 10, height - 14, Theme.TEXT_3);
	}

	private int action(Ui ui, int order, int x, int y, int w, int h, Icon icon, String label, Widgets.Variant v, Runnable run) {
		int dy = Math.round((1 - stagger(order)) * 10);
		Widgets.button(ui, label, x, y + dy, w, h, icon, label, v, () -> click(run));
		return y + h;
	}

	private int listItem(Ui ui, int order, int x, int y, int w, int h, Icon icon, String label, Runnable run) {
		GuiGraphics g = ui.g;
		float a = stagger(order);
		int iy = y + Math.round((1 - a) * 10);
		boolean hov = ui.clickable(new Key("item", label), x - 6, iy, w + 12, h, (b, mx, my) -> click(run));
		float t = ui.anim.of(new Key("item-h", label), hov, 20f);
		if (t > 0.01f) Draw.round(g, x - 6, iy, w + 12, h, Theme.R_MD, Colors.withAlpha(0xFFFFFF, Math.round(12 * t)));
		Widgets.iconTile(g, x, iy + (h - 20) / 2, 20, icon, t * 0.7f);
		Type.LABEL.middle(g, label, x + 28 + t * 2, iy, h, Colors.fade(Colors.lerp(Theme.TEXT_2, Theme.TEXT, t), a));
		Icon.ARROW_RIGHT.draw(g, x + w - 12 + t * 2, iy + (h - 10) / 2f, 10, Colors.fade(Theme.TEXT_3, Math.max(0.35f, t)));
		return y + h + 2;
	}

	private void click(Runnable run) {
		minecraft.getSoundManager().play(SimpleSoundInstance.forUI(SoundEvents.UI_BUTTON_CLICK, 1f));
		run.run();
	}

	private void particles(Ui ui) {
		if (!VisualPvP.get(MainMenuModule.class).particles.on()) return;
		for (float[] p : particles) {
			p[1] -= p[2] * ui.dt;
			if (p[1] < -0.02f) { p[1] = 1.02f; p[0] = (float) Math.random(); }
			float twinkle = 0.55f + 0.45f * (float) Math.sin(System.currentTimeMillis() / 900.0 + p[0] * 40);
			Draw.circle(ui.g, p[0] * width, p[1] * height, p[3], Colors.withAlpha(0xFFFFFF, Math.round(70 * twinkle * p[3] / 1.4f)));
		}
	}
}
