package net.visualpvp.hud;

import net.minecraft.client.gui.GuiGraphics;
import net.visualpvp.module.Category;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ColorSetting;
import net.visualpvp.setting.ModeSetting;
import net.visualpvp.ui.Theme;
import net.visualpvp.ui.Type;

/** Classic "info box" element: one line of text in a rounded panel. */
public abstract class TextHudModule extends HudModule {
	protected final BoolSetting background;
	protected final ColorSetting bgColor;
	protected final ColorSetting textColor;
	protected final BoolSetting shadow;
	protected final ModeSetting brackets;
	protected final BoolSetting accentBar;

	protected TextHudModule(String name, String description, boolean enabled, double x, double y) {
		this(name, description, Category.HUD, enabled, x, y);
	}

	protected TextHudModule(String name, String description, Category category, boolean enabled, double x, double y) {
		super(name, description, category, enabled, x, y);
		background = bool("Background", true);
		bgColor = color("Background Color", Theme.HUD_BG).visibleWhen(background::on);
		accentBar = bool("Accent Bar", true).visibleWhen(background::on);
		textColor = color("Text Color", 0xFFEDEEF2);
		shadow = bool("Text Shadow", false);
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
		float tw = Type.LABEL.width(text);
		boolean bg = background.on();
		boolean mark = bg && accentBar.on();
		int padL = bg ? (mark ? 12 : 8) : 0, padR = bg ? 8 : 0;
		width = Math.max(bg ? 48 : 8, (int) Math.ceil(tw) + padL + padR);
		height = bg ? 17 : 8;
		if (bg) {
			HudStyle.panel(g, 0, 0, width, height, bgColor.color());
			if (mark) HudStyle.accentMark(g, 5, 0, height);
		}
		float x = bg ? padL + (width - padL - padR - tw) / 2f : 0;
		Type.LABEL.draw(g, text, x, bg ? (height - Type.LABEL.cap()) / 2f : 1, textColor.color(), shadow.on());
	}
}
