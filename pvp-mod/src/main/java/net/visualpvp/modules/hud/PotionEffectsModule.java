package net.visualpvp.modules.hud;

import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.renderer.RenderPipelines;
import net.minecraft.network.chat.Component;
import net.minecraft.util.StringUtil;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.effect.MobEffects;
import net.visualpvp.hud.HudModule;
import net.visualpvp.hud.HudStyle;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.ui.Draw;
import net.visualpvp.ui.Theme;
import net.visualpvp.ui.Type;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;

public class PotionEffectsModule extends HudModule {
	private final BoolSetting hideVanilla = bool("Hide Vanilla Icons", true);
	private final BoolSetting background = bool("Background", false);
	private final ColorSetting bgColor = color("Background Color", Theme.HUD_BG).visibleWhen(background::on);
	private final BoolSetting blink = bool("Blink When Ending", true);

	public PotionEffectsModule() { super("Potion Effects", "Active effects with time left", true, 0.005, 0.40); }

	public boolean hidesVanilla() { return isEnabled() && hideVanilla.on(); }

	@Override
	public boolean shouldRender() { return mc.player != null && !mc.player.getActiveEffects().isEmpty(); }

	@Override
	public void render(GuiGraphics g, boolean editor) {
		List<MobEffectInstance> list = new ArrayList<>();
		if (mc.player != null) list.addAll(mc.player.getActiveEffects());
		if (list.isEmpty() && editor) {
			list.add(new MobEffectInstance(MobEffects.SPEED, 20 * 90, 1));
			list.add(new MobEffectInstance(MobEffects.STRENGTH, 20 * 45, 0));
		}
		list.sort(Comparator.comparingInt(MobEffectInstance::getDuration).reversed());
		float tickrate = mc.level != null ? mc.level.tickRateManager().tickrate() : 20f;
		int rowH = 24, gap = 2;
		float maxW = 56;
		List<String[]> rows = new ArrayList<>();
		for (MobEffectInstance e : list) {
			String name = e.getEffect().value().getDisplayName().getString();
			int level = e.getAmplifier() + 1;
			// vanilla only has numeral translations up to X
			if (level > 1) name += " " + (level <= 10 ? Component.translatable("enchantment.level." + level).getString() : String.valueOf(level));
			String time = e.isInfiniteDuration() ? "∞" : StringUtil.formatTickDuration(e.getDuration(), tickrate);
			rows.add(new String[]{name, time});
			maxW = Math.max(maxW, Math.max(Type.LABEL.width(name), Type.MONO.width(time)));
		}
		width = Math.round(maxW) + 34;
		height = Math.max(rowH, rows.size() * (rowH + gap) - gap);
		for (int i = 0; i < list.size(); i++) {
			MobEffectInstance e = list.get(i);
			int y = i * (rowH + gap);
			if (background.on()) HudStyle.panel(g, 0, y, width, rowH, bgColor.color());
			g.blitSprite(RenderPipelines.GUI_TEXTURED, Gui.getMobEffectSprite(e.getEffect()), 4, y + 3, 18, 18);
			Type.LABEL.draw(g, rows.get(i)[0], 28, y + 5, Theme.TEXT, !background.on());
			boolean ending = blink.on() && e.endsWithin(200) && (System.currentTimeMillis() / 400) % 2 == 0;
			Type.MONO.draw(g, rows.get(i)[1], 28, y + 14, ending ? Theme.DANGER : Theme.TEXT_2, !background.on());
		}
	}
}
