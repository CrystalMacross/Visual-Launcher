package net.visualpvp.ui;

import net.minecraft.client.Minecraft;
import net.minecraft.client.input.CharacterEvent;
import net.minecraft.client.input.KeyEvent;
import org.lwjgl.glfw.GLFW;

import java.util.function.Consumer;
import java.util.function.IntPredicate;

/** State of a single-line text input. The field instance doubles as its focus id. */
public final class TextField {
	public String text = "";
	public final int maxLength;
	private final IntPredicate allowed;
	private Consumer<String> onChange = s -> {};
	private Consumer<String> onSubmit = s -> {};
	long lastEdit;

	public TextField(int maxLength, IntPredicate allowed) {
		this.maxLength = maxLength;
		this.allowed = allowed;
	}

	public TextField onChange(Consumer<String> c) { this.onChange = c; return this; }
	public TextField onSubmit(Consumer<String> c) { this.onSubmit = c; return this; }

	public void set(String s) { text = s; }

	/** @return true when the key was consumed. Escape and Enter release focus (handled by caller). */
	boolean key(KeyEvent e) {
		int k = e.key();
		if (k == GLFW.GLFW_KEY_BACKSPACE) {
			if (!text.isEmpty()) {
				text = e.hasControlDown() ? "" : text.substring(0, text.length() - 1);
				changed();
			}
			return true;
		}
		if (e.isPaste()) {
			String clip = Minecraft.getInstance().keyboardHandler.getClipboard();
			for (char c : clip.toCharArray()) insert(c);
			changed();
			return true;
		}
		if (e.isSelectAll()) {
			text = "";
			changed();
			return true;
		}
		if (k == GLFW.GLFW_KEY_ENTER || k == GLFW.GLFW_KEY_KP_ENTER) {
			onSubmit.accept(text);
			return true;
		}
		return k != GLFW.GLFW_KEY_ESCAPE;
	}

	boolean typed(CharacterEvent e) {
		if (insert(e.codepoint())) changed();
		return true;
	}

	private boolean insert(int cp) {
		if (text.length() >= maxLength || !allowed.test(cp) || Character.isISOControl(cp)) return false;
		text += new String(Character.toChars(cp));
		return true;
	}

	private void changed() {
		lastEdit = System.currentTimeMillis();
		onChange.accept(text);
	}
}
