package net.visualpvp.modules.pvp;

import com.mojang.blaze3d.platform.InputConstants;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.minecraft.client.KeyMapping;
import net.visualpvp.hud.TextHudModule;
import net.visualpvp.module.Category;
import net.visualpvp.setting.BoolSetting;
import org.lwjgl.glfw.GLFW;

public class ToggleSprintModule extends TextHudModule {
	private final BoolSetting toggleSneak = bool("Toggle Sneak", false);
	private final BoolSetting showHud = bool("Show Status", true);
	private boolean sprintToggled = true;
	private boolean sneakToggled;
	private boolean lastSprintPhysical, lastSneakPhysical;

	public ToggleSprintModule() {
		super("Toggle Sprint", "Press sprint once to keep sprinting", Category.PVP, true, 0.005, 0.965);
	}

	private static boolean physical(KeyMapping km) {
		InputConstants.Key key = KeyBindingHelper.getBoundKeyOf(km);
		long win = mc.getWindow().handle();
		if (key.getType() == InputConstants.Type.MOUSE) return GLFW.glfwGetMouseButton(win, key.getValue()) == GLFW.GLFW_PRESS;
		if (key.getValue() == InputConstants.UNKNOWN.getValue()) return false;
		return InputConstants.isKeyDown(mc.getWindow(), key.getValue());
	}

	@Override
	public void onTick() {
		if (mc.player == null) return;
		boolean typing = mc.screen != null;
		boolean sprint = !typing && physical(mc.options.keySprint);
		if (sprint && !lastSprintPhysical) sprintToggled = !sprintToggled;
		lastSprintPhysical = sprint;
		if (!typing) mc.options.keySprint.setDown(sprintToggled || sprint);

		if (toggleSneak.on()) {
			boolean sneak = !typing && physical(mc.options.keyShift);
			if (sneak && !lastSneakPhysical) sneakToggled = !sneakToggled;
			lastSneakPhysical = sneak;
			if (!typing) mc.options.keyShift.setDown(sneakToggled || sneak);
		} else if (sneakToggled) {
			sneakToggled = false;
			mc.options.keyShift.setDown(physical(mc.options.keyShift));
		}
	}

	@Override
	protected void onDisable() {
		if (mc.options == null) return;
		mc.options.keySprint.setDown(false);
		if (sneakToggled) mc.options.keyShift.setDown(false);
		sneakToggled = false;
	}

	@Override
	public boolean shouldRender() { return showHud.on(); }

	@Override
	protected String getText(boolean editor) {
		if (mc.player != null && mc.player.isShiftKeyDown()) return sneakToggled ? "Sneaking (Toggled)" : "Sneaking (Key Held)";
		if (mc.player != null && mc.player.isPassenger()) return "Riding";
		if (mc.player != null && mc.player.getAbilities().flying) return "Flying";
		if (sprintToggled) return "Sprinting (Toggled)";
		return lastSprintPhysical ? "Sprinting (Key Held)" : "Walking";
	}
}
