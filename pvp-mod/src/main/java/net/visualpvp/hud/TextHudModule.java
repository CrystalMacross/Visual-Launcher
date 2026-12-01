package net.visualpvp.hud;

import net.minecraft.client.gui.GuiGraphics;
import net.visualpvp.VisualPvP;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.setting.ModeSetting;
import net.visualpvp.util.Render2D;

/** Classic "info box" element: one line of text in a rounded box. */
public abstract class TextHudModule extends HudModule {
	protected final BoolSetting background;
	protected final ColorSetting bgColor;
	protected final ColorSetting textColor;
	protected final BoolSetting shadow;
	protected final ModeSetting brackets;
	protected final BoolSetting accentBar;

	protected TextHudModule(String name, String description, boolean enabled, double x, double y) {
		this(name, description, net.visualpvp.module.Category.HUD, enabled, x, y);
	}

	protected TextHudModule(String name, String description, net.visualpvp.module.Category category, boolean enabled, double x, double y) {
		super(name, description, category, enabled, x, y);
		background = bool("Background", true);
		bgColor = color("Background Color", 0x90101018).visibleWhen(background::on);
		accentBar = bool("Accent Bar", true).visibleWhen(background::on);
		textColor = color("Text Color", 0xFFFFFFFF);
		shadow = bool("Text Shadow", true);
		brackets = mode("Brackets", "None", "None", "[ ]", "( )", "< >");
	}

	protected abstract String getText(boolean editor);

	@Override
	public void render(GuiGraphics g, boolean editor) {
		String text = getText(editor);
		if (text == null) text = "";
		switch (brackets.get()) {
			case "[ ]" -> text = "[" + text + "]";
			case "( )" -> text = "(" + text + ")";
			case "< >" -> text = "<" + text + ">";
			default -> {}
		}
		int tw = Render2D.width(text);
		boolean bg = background.on();
		int padX = bg ? 6 : 0;
		width = Math.max(bg ? 56 : 8, tw + padX * 2);
		height = bg ? 16 : 9;
		if (bg) {
			Render2D.rounded(g, 0, 0, width, height, 4, bgColor.color());
			if (accentBar.on()) Render2D.rounded(g, 1, 4, 2, height - 8, 1, VisualPvP.accent());
		}
		Render2D.text(g, text, (width - tw) / 2, bg ? 4 : 0, textColor.color(), shadow.on());
	}
}
