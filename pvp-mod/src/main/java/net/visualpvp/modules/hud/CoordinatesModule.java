package net.visualpvp.modules.hud;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.core.BlockPos;
import net.visualpvp.hud.HudModule;
import net.visualpvp.hud.HudStyle;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.ui.Theme;
import net.visualpvp.ui.Type;

import java.util.ArrayList;
import java.util.List;

public class CoordinatesModule extends HudModule {
	private final BoolSetting showDirection = bool("Show Direction", true);
	private final BoolSetting showBiome = bool("Show Biome", true);
	private final BoolSetting background = bool("Background", false);
	private final ColorSetting bgColor = color("Background Color", Theme.HUD_BG).visibleWhen(background::on);
	private final ColorSetting labelColor = color("Label Color", 0xFFB48CFF);
	private final BoolSetting useAccent = bool("Accent Labels", true);

	public CoordinatesModule() { super("Coordinates", "XYZ position, facing and biome", true, 0.005, 0.26); }

	@Override
	public void render(GuiGraphics g, boolean editor) {
		List<String[]> lines = new ArrayList<>();
		double x = 0, y = 64, z = 0;
		String facing = "North", biome = "Plains";
		if (mc.player != null) {
			x = mc.player.getX(); y = mc.player.getY(); z = mc.player.getZ();
			facing = cap(mc.player.getDirection().getName());
			if (mc.level != null) {
				biome = mc.level.getBiome(BlockPos.containing(x, y, z)).unwrapKey()
					.map(k -> pretty(k.identifier().getPath())).orElse("?");
			}
		}
		lines.add(new String[]{"X", String.format(java.util.Locale.ROOT, "%.1f", x)});
		lines.add(new String[]{"Y", String.format(java.util.Locale.ROOT, "%.1f", y)});
		lines.add(new String[]{"Z", String.format(java.util.Locale.ROOT, "%.1f", z)});
		if (showDirection.on()) lines.add(new String[]{"F", facing});
		if (showBiome.on()) lines.add(new String[]{"B", biome});
		float w = 0;
		for (String[] l : lines) w = Math.max(w, Type.LABEL.width(l[1]));
		int lineH = 11, pad = background.on() ? 6 : 0;
		width = Math.round(w) + 14 + pad * 2;
		height = lines.size() * lineH - 3 + pad * 2;
		if (background.on()) HudStyle.panel(g, 0, 0, width, height, bgColor.color());
		int lc = useAccent.on() ? Theme.accent() : labelColor.color();
		for (int i = 0; i < lines.size(); i++) {
			float ty = pad + i * lineH;
			Type.MONO.draw(g, lines.get(i)[0], pad, ty + 0.5f, lc, !background.on());
			Type.LABEL.draw(g, lines.get(i)[1], pad + 12, ty, Theme.TEXT, !background.on());
		}
	}

	private static String cap(String s) { return s.isEmpty() ? s : Character.toUpperCase(s.charAt(0)) + s.substring(1); }

	private static String pretty(String path) {
		StringBuilder sb = new StringBuilder();
		for (String part : path.split("_")) {
			if (!sb.isEmpty()) sb.append(' ');
			sb.append(cap(part));
		}
		return sb.toString();
	}
}
