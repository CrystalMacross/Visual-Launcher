package net.visualpvp.module;

public enum Category {
	HUD("HUD", "▦"),
	PVP("PvP", "⚔"),
	VISUAL("Visual", "◉"),
	UTILITY("Utility", "⚙");

	public final String title;
	public final String icon;

	Category(String title, String icon) {
		this.title = title;
		this.icon = icon;
	}
}
