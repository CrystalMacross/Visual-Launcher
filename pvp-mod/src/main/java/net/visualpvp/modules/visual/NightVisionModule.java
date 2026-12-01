package net.visualpvp.modules.visual;

import net.visualpvp.module.Category;
import net.visualpvp.module.Module;

/** The real night vision lighting without the potion effect (client-side only). */
public class NightVisionModule extends Module {
	public NightVisionModule() { super("Night Vision", "Night vision lighting without the potion", Category.VISUAL, false); }

	/** Used by the lighting mixins. */
	public static boolean active() {
		return net.visualpvp.VisualPvP.modules() != null && net.visualpvp.VisualPvP.get(NightVisionModule.class).isEnabled();
	}
}
