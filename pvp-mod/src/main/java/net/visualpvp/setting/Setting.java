package net.visualpvp.setting;

import com.google.gson.JsonElement;

import java.util.function.BooleanSupplier;

public abstract class Setting<T> {
	public final String name;
	protected T value;
	public final T defaultValue;
	private BooleanSupplier visible = () -> true;

	protected Setting(String name, T def) {
		this.name = name;
		this.value = def;
		this.defaultValue = def;
	}

	public T get() { return value; }
	public void set(T v) { this.value = v; }
	public void reset() { this.value = defaultValue; }

	@SuppressWarnings("unchecked")
	public <S extends Setting<T>> S visibleWhen(BooleanSupplier supplier) {
		this.visible = supplier;
		return (S) this;
	}

	public boolean isVisible() { return visible.getAsBoolean(); }

	public abstract JsonElement save();
	public abstract void load(JsonElement element);
}
