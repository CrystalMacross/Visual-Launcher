package net.cpvpessentials.gui;

import java.util.ArrayList;
import java.util.List;
import java.util.function.IntConsumer;
import java.util.function.IntFunction;
import java.util.function.IntSupplier;
import java.util.function.Supplier;

import net.cpvpessentials.config.CpvpConfig;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;

/** One feature of the mod as shown in the menu: icon, name, master switch and its settings. */
public final class Module {
	final String id;
	final Supplier<ItemStack> iconFactory;
	final Setting.BoolGetter enabled;
	final Setting.BoolSetter setEnabled;
	final List<Setting> settings = new ArrayList<>();
	/** Copies this module's values from a fresh default config. */
	final java.util.function.BiConsumer<CpvpConfig, CpvpConfig> reset;
	private ItemStack icon;

	Module(String id, Supplier<ItemStack> iconFactory, Setting.BoolGetter enabled, Setting.BoolSetter setEnabled,
			java.util.function.BiConsumer<CpvpConfig, CpvpConfig> reset) {
		this.id = id;
		this.iconFactory = iconFactory;
		this.enabled = enabled;
		this.setEnabled = value -> {
			setEnabled.set(value);
			CpvpConfig.markDirty();
		};
		this.reset = reset;
	}

	/**
	 * The item shown next to the module. In Minecraft 26.4 items only get their data once a world is loaded, so on
	 * the title screen the menu shows no item icons (asking for one there would crash).
	 */
	ItemStack icon() {
		if (icon == null) {
			if (!itemsReady()) {
				return ItemStack.EMPTY;
			}
			icon = iconFactory.get();
		}
		return icon;
	}

	private static boolean itemsReady() {
		return net.minecraft.world.item.Items.TOTEM_OF_UNDYING.builtInRegistryHolder().areComponentsBound();
	}

	Component name() {
		return Component.translatable("cpvpessentials.module." + id);
	}

	Component description() {
		return Component.translatable("cpvpessentials.module." + id + ".desc");
	}

	boolean isEnabled() {
		return enabled.get();
	}

	// ---- builder helpers --------------------------------------------------------------------------

	Module toggle(String key, Setting.BoolGetter getter, Setting.BoolSetter setter) {
		return add(new Setting.Toggle(key, getter, value -> {
			setter.set(value);
			CpvpConfig.markDirty();
		}));
	}

	Module slider(String key, int min, int max, IntSupplier getter, IntConsumer setter, IntFunction<String> format) {
		return add(new Setting.Slider(key, min, max, getter, value -> {
			setter.accept(value);
			CpvpConfig.markDirty();
		}, format));
	}

	Module color(String key, int[] presets, IntSupplier getter, IntConsumer setter) {
		return add(new Setting.ColorPick(key, presets, getter, value -> {
			setter.accept(value);
			CpvpConfig.markDirty();
		}));
	}

	Module button(String key, Runnable action) {
		return add(new Setting.Button(key, action));
	}

	Module info(String key) {
		return add(new Setting.Info(key));
	}

	Module add(Setting setting) {
		settings.add(setting);
		return this;
	}

	/** Makes the last added setting conditional. */
	Module onlyIf(java.util.function.BooleanSupplier condition) {
		settings.get(settings.size() - 1).showIf(condition);
		return this;
	}
}
