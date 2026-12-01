package net.visualpvp.modules.visual;

import net.minecraft.client.renderer.block.model.BakedQuad;
import net.visualpvp.VisualPvP;
import net.visualpvp.module.Category;
import net.visualpvp.module.Module;
import net.visualpvp.setting.BoolSetting;
import net.visualpvp.setting.SliderSetting;

import java.util.ArrayList;
import java.util.IdentityHashMap;
import java.util.List;
import java.util.Map;

/** Totem pop size and transparency, and no hand equip animation for totems. */
public class TotemTweaksModule extends Module {
	public final SliderSetting popSize = slider("Pop Size", 100, 10, 200, 5, "%");
	public final SliderSetting popOpacity = slider("Pop Opacity", 100, 5, 100, 5, "%");
	public final BoolSetting noEquipAnimation = bool("No Equip Animation", true);

	/** True while the totem pop item is being submitted (set by the screen effect mixin). */
	public static boolean renderingPop;
	/** Quad lists rewritten to use the tint channel, so the pop can be made transparent. */
	private static final Map<List<BakedQuad>, List<BakedQuad>> TINTED = new IdentityHashMap<>();

	public TotemTweaksModule() { super("Totem Tweaks", "Totem pop size, transparency and no equip animation", Category.VISUAL, true); }

	public static TotemTweaksModule get() { return VisualPvP.modules() == null ? null : VisualPvP.get(TotemTweaksModule.class); }

	public static boolean active() {
		TotemTweaksModule m = get();
		return m != null && m.isEnabled();
	}

	public float scale() { return popSize.f() / 100f; }
	public float opacity() { return popOpacity.f() / 100f; }

	/** Same quads, but every one samples tint 0 so the pop's alpha applies to all of them. */
	public static List<BakedQuad> tinted(List<BakedQuad> quads) {
		if (TINTED.size() > 64) TINTED.clear();
		return TINTED.computeIfAbsent(quads, q -> {
			List<BakedQuad> out = new ArrayList<>(q.size());
			for (BakedQuad b : q) {
				out.add(new BakedQuad(b.position0(), b.position1(), b.position2(), b.position3(), b.packedUV0(), b.packedUV1(),
					b.packedUV2(), b.packedUV3(), 0, b.direction(), b.sprite(), b.shade(), b.lightEmission()));
			}
			return out;
		});
	}
}
