package net.visualpvp.modules.visual;

import net.minecraft.client.CameraType;
import net.minecraft.util.Mth;
import net.visualpvp.VisualPvP;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.ModeSetting;

public class FreelookModule extends Module {
	private final ModeSetting activation = mode("Activation", "Hold", "Hold", "Toggle");
	private final BoolSetting invertY = bool("Invert Pitch", false);
	private final ModeSetting perspective = mode("Perspective", "Third Person Back", "Third Person Back", "Third Person Front", "First Person");

	private boolean active;
	private boolean toggled;
	private boolean lastKey;
	private CameraType previous;
	public float yaw, pitch;

	public FreelookModule() { super("Freelook", "Look around without turning (hold Left Alt)", Category.VISUAL, true); }

	public boolean isActive() { return active; }

	@Override
	public void onTick() {
		boolean key = mc.screen == null && VisualPvP.freelookKey.isDown();
		boolean want;
		if (activation.is("Toggle")) {
			if (key && !lastKey) toggled = !toggled;
			want = toggled;
		} else {
			want = key;
		}
		lastKey = key;
		if (mc.player == null) want = false;
		if (want && !active) start();
		else if (!want && active) stop();
	}

	private void start() {
		active = true;
		yaw = mc.player.getYRot();
		pitch = mc.player.getXRot();
		previous = mc.options.getCameraType();
		CameraType t = switch (perspective.get()) {
			case "Third Person Front" -> CameraType.THIRD_PERSON_FRONT;
			case "First Person" -> CameraType.FIRST_PERSON;
			default -> CameraType.THIRD_PERSON_BACK;
		};
		mc.options.setCameraType(t);
	}

	private void stop() {
		active = false;
		toggled = false;
		if (previous != null) mc.options.setCameraType(previous);
	}

	@Override
	protected void onDisable() { if (active) stop(); }

	/** Mouse movement while freelooking: rotate the camera only. */
	public void turn(double dx, double dy) {
		yaw += (float) dx * 0.15f;
		pitch += (float) (invertY.on() ? -dy : dy) * 0.15f;
		pitch = Mth.clamp(pitch, -90f, 90f);
	}

	public float cameraYaw() { return yaw; }
	public float cameraPitch() { return pitch; }
}
