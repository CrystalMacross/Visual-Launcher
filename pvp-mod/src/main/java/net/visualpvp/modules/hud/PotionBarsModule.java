package net.visualpvp.modules.hud;

import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.effect.MobEffects;
import net.visualpvp.hud.HudModule;
import net.visualpvp.hud.HudStyle;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.ui.Colors;
import net.visualpvp.ui.Draw;
import net.visualpvp.ui.Theme;
import net.visualpvp.ui.Type;

import java.util.ArrayList;
import java.util.List;

/** Potion effects as bars that shrink as the effect runs out. */
public class PotionBarsModule extends HudModule {
	private static final int BAR_W = 56, ROW = 22;
	private final ColorSetting bar = color("Bar Color", 0xFF8B5CF6);
	private final BoolSetting background = bool("Background", true);
	private final ColorSetting bgColor = color("Background Color", Theme.HUD_BG).visibleWhen(background::on);

	public PotionBarsModule() { super("Potion Bars", "Effects as shrinking bars", true, 0.005, 0.55); }

	private List<MobEffectInstance> effects(boolean editor) {
		List<MobEffectInstance> list = new ArrayList<>();
		if (mc.player != null) list.addAll(mc.player.getActiveEffects());
		if (list.isEmpty() && editor) {
			list.add(new MobEffectInstance(MobEffects.SPEED, 20 * 90, 1));
			list.add(new MobEffectInstance(MobEffects.STRENGTH, 20 * 45, 0));
		}
		return list;
	}

	@Override
	public boolean shouldRender() { return mc.player != null && !mc.player.getActiveEffects().isEmpty(); }

	@Override
	public void render(GuiGraphics g, boolean editor) {
		List<MobEffectInstance> list = effects(editor);
		width = 28 + BAR_W + 40;
		height = Math.max(ROW, list.size() * ROW) - 4;
		for (int i = 0; i < list.size(); i++) {
			MobEffectInstance e = list.get(i);
			int y = i * ROW;
			if (background.on()) HudStyle.panel(g, 0, y, width, ROW - 4, bgColor.color());
			g.blitSprite(RenderPipelines.GUI_TEXTURED, Gui.getMobEffectSprite(e.getEffect()), 4, y + 1, 14, 14);
			Type.CAPTION.middle(g, Type.CAPTION.ellipsize(e.getEffect().value().getDisplayName().getString(), 0), 0, 0, 0, 0);
			float f = e.isInfiniteDuration() ? 1f : Math.min(1f, e.getDuration() / 6000f);
			int bx = 22, by = y + 6;
			Draw.round(g, bx, by, BAR_W, 4, 2, 0x26FFFFFF);
			Draw.round(g, bx, by, Math.max(4, Math.round(BAR_W * f)), 4, 2, Colors.lerp(Theme.DANGER, bar.color(), Math.min(1f, f * 2)));
			String time = e.isInfiniteDuration() ? "∞" : String.valueOf(e.getDuration() / 20) + "s";
			Type.MONO.right(g, time, bx + BAR_W + 36, y + (ROW - 4 - Type.MONO.cap()) / 2f, Theme.TEXT_2);
		}
	}
}
