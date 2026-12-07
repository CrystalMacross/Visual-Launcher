package net.cpvpessentials.gui;

import java.util.function.BooleanSupplier;
import java.util.function.IntConsumer;
import java.util.function.IntFunction;
import java.util.function.IntSupplier;

import net.minecraft.network.chat.Component;

/** One row on a module page. */
public abstract sealed class Setting permits Setting.Toggle, Setting.Slider, Setting.ColorPick, Setting.Button, Setting.Info {
	final String key;
	BooleanSupplier visible = () -> true;

	Setting(String key) {
		this.key = key;
	}

	Component label() {
		return Component.translatable("cpvpessentials.setting." + key);
	}

	/** Only shown while the condition is true (e.g. "particle amount" only while particles are on). */
	Setting showIf(BooleanSupplier condition) {
		this.visible = condition;
		return this;
	}

	public interface BoolGetter {
		boolean get();
	}

	public interface BoolSetter {
		void set(boolean value);
	}

	/** On / off switch. */
	public static final class Toggle extends Setting {
		final BoolGetter getter;
		final BoolSetter setter;

		Toggle(String key, BoolGetter getter, BoolSetter setter) {
			super(key);
			this.getter = getter;
			this.setter = setter;
		}
	}

	/** Integer slider. */
	public static final class Slider extends Setting {
		final int min;
		final int max;
		final IntSupplier getter;
		final IntConsumer setter;
		final IntFunction<String> format;

		Slider(String key, int min, int max, IntSupplier getter, IntConsumer setter, IntFunction<String> format) {
			super(key);
			this.min = min;
			this.max = max;
			this.getter = getter;
			this.setter = setter;
			this.format = format;
		}

		float fraction() {
			return max == min ? 0f : (getter.getAsInt() - min) / (float) (max - min);
		}

		void setFraction(float fraction) {
			float f = Math.max(0f, Math.min(1f, fraction));
			int value = min + Math.round(f * (max - min));
			if (value != getter.getAsInt()) {
				setter.accept(value);
			}
		}
	}

	/** Colour from a palette of presets (RGB, no alpha). */
	public static final class ColorPick extends Setting {
		final int[] presets;
		final IntSupplier getter;
		final IntConsumer setter;

		ColorPick(String key, int[] presets, IntSupplier getter, IntConsumer setter) {
			super(key);
			this.presets = presets;
			this.getter = getter;
			this.setter = setter;
		}
	}

	/** A button that runs an action. */
	public static final class Button extends Setting {
		final Runnable action;

		Button(String key, Runnable action) {
			super(key);
			this.action = action;
		}
	}

	/** A hint card with a short text. */
	public static final class Info extends Setting {
		Info(String key) {
			super(key);
		}

		Component text() {
			return Component.translatable("cpvpessentials.hint." + key);
		}
	}
}
