#!/usr/bin/env python3
"""
Generates the UI assets of Visual PvP:
  * subsetted Geist / Geist Mono / Lucide fonts + Minecraft font definitions
    (one definition per GUI scale so glyphs are rasterised at native resolution)
  * anti-aliased GUI sprites (nine-slice rounded rects, outlines, shadows, gradients)

Usage: python3 tools/gen_ui_assets.py <geist-package-dir> <lucide-static-package-dir>
Requires: Pillow, fonttools
"""
import json, os, sys
from PIL import Image, ImageDraw, ImageFilter
from fontTools import subset
from fontTools.ttLib import TTFont

ROOT = os.path.join(os.path.dirname(__file__), "..", "src", "main", "resources", "assets", "visualpvp")
FONT_DIR = os.path.join(ROOT, "font")
SPRITES = os.path.join(ROOT, "textures", "gui", "sprites")
DENSITY = 4  # texels per GUI pixel

# --------------------------------------------------------------------------- fonts
TEXT_UNICODES = "U+0020-007E,U+00A0-00FF,U+2013-2014,U+2018-201E,U+2022,U+2026,U+2190-2193,U+221E,U+2318,U+00B0"
ICONS = {  # name -> lucide codepoint, mirrored in Icon.java
    "search": 0xe151, "x": 0xe1b2, "chevron-left": 0xe06e, "chevron-right": 0xe06f, "chevron-down": 0xe06d,
    "chevron-up": 0xe070, "check": 0xe06c, "sliders-horizontal": 0xe29a, "rotate-ccw": 0xe148, "layout-grid": 0xe0ff,
    "layout-dashboard": 0xe1c1, "sparkles": 0xe412, "zap": 0xe1b4, "swords": 0xe2b4, "eye": 0xe0ba, "eye-off": 0xe0bb,
    "wrench": 0xe1b1, "palette": 0xe1dd, "layers": 0xe529, "move": 0xe121, "plus": 0xe13d, "minus": 0xe11c,
    "power": 0xe140, "info": 0xe0f9, "keyboard": 0xe284, "monitor": 0xe11d, "gamepad-2": 0xe0df, "users": 0xe1a4,
    "log-out": 0xe10e, "globe": 0xe0e8, "gauge": 0xe1bf, "mouse-pointer-click": 0xe120, "wifi": 0xe1ae,
    "shield": 0xe158, "flask-conical": 0xe0d5, "map-pin": 0xe111, "compass": 0xe09b, "ruler": 0xe14b,
    "flame": 0xe0d2, "clock": 0xe087, "activity": 0xe038, "server": 0xe153, "memory-stick": 0xe445,
    "heart-pulse": 0xe36e, "stamp": 0xe3bb, "footprints": 0xe3b9, "crosshair": 0xe0ac, "droplet": 0xe0b4,
    "camera-off": 0xe065, "flame-kindling": 0xe53a, "box": 0xe061, "zoom-in": 0xe1b6, "sun": 0xe178,
    "sun-moon": 0xe2b2, "cloud-sun": 0xe216, "panel-top": 0xe435, "message-square": 0xe117,
    "party-popper": 0xe343, "circle-check": 0xe226, "pipette": 0xe13b, "settings": 0xe154, "app-window": 0xe426,
    "target": 0xe180, "arrow-right": 0xe049, "boxes": 0xe2d0, "user": 0xe19f, "command": 0xe09a, "star": 0xe176, "scan": 0xe257,
}
# style -> (file, size). Sizes are in GUI pixels.
TEXT_STYLES = {
    "caption": ("Geist-Medium.ttf", 6.5),
    "body": ("Geist-Regular.ttf", 8.0),
    "label": ("Geist-Medium.ttf", 8.0),
    "heading": ("Geist-SemiBold.ttf", 10.0),
    "title": ("Geist-SemiBold.ttf", 13.0),
    "display": ("Geist-Bold.ttf", 28.0),
    "mono": ("GeistMono-Medium.ttf", 7.0),
}
ICON_SIZES = [7, 8, 10, 12, 16]
SCALES = [1, 2, 3, 4]


def build_fonts(geist, lucide):
    os.makedirs(FONT_DIR, exist_ok=True)
    srcs = {
        "Geist-Regular.ttf": os.path.join(geist, "dist/fonts/geist-sans/Geist-Regular.ttf"),
        "Geist-Medium.ttf": os.path.join(geist, "dist/fonts/geist-sans/Geist-Medium.ttf"),
        "Geist-SemiBold.ttf": os.path.join(geist, "dist/fonts/geist-sans/Geist-SemiBold.ttf"),
        "Geist-Bold.ttf": os.path.join(geist, "dist/fonts/geist-sans/Geist-Bold.ttf"),
        "GeistMono-Medium.ttf": os.path.join(geist, "dist/fonts/geist-mono/GeistMono-Medium.ttf"),
    }
    for name, src in srcs.items():
        subset_font(src, os.path.join(FONT_DIR, name.lower()), parse_ranges(TEXT_UNICODES))
    subset_font(os.path.join(lucide, "font/lucide.ttf"), os.path.join(FONT_DIR, "lucide.ttf"), list(ICONS.values()))

    for style, (file, size) in TEXT_STYLES.items():
        for s in SCALES:
            write_font(f"{style}_{s}", file.lower(), size, s)
    for size in ICON_SIZES:
        for s in SCALES:
            write_font(f"icon{size}_{s}", "lucide.ttf", size, s)


def parse_ranges(spec):
    out = []
    for part in spec.split(","):
        part = part.replace("U+", "")
        a, _, b = part.partition("-")
        out.extend(range(int(a, 16), int(b or a, 16) + 1))
    return out


def subset_font(src, out, unicodes):
    # Minecraft only uses glyph outlines, advances and the cmap, so layout tables are dropped
    # before subsetting (some of them do not parse cleanly).
    font = TTFont(src, lazy=False)
    for tag in ("GSUB", "GPOS", "GDEF", "kern", "STAT"):
        if tag in font:
            del font[tag]
    options = subset.Options()
    options.hinting = False
    options.desubroutinize = True
    options.layout_features = []
    sub = subset.Subsetter(options)
    sub.populate(unicodes=unicodes)
    sub.subset(font)
    font.save(out)


def write_font(name, file, size, oversample):
    data = {"providers": [{"type": "ttf", "file": "visualpvp:" + file, "size": size,
                           "oversample": float(oversample), "shift": [0, 0]}]}
    with open(os.path.join(FONT_DIR, name + ".json"), "w") as f:
        json.dump(data, f)


# --------------------------------------------------------------------------- sprites
def save(img, name, meta):
    os.makedirs(os.path.dirname(os.path.join(SPRITES, name)), exist_ok=True)
    img.save(os.path.join(SPRITES, name + ".png"), optimize=True)
    with open(os.path.join(SPRITES, name + ".png.mcmeta"), "w") as f:
        json.dump({"gui": {"scaling": meta}}, f)


def supersampled_round(size_px, radius_px, inset_px=0.0, outline=None):
    ss = 4
    big = Image.new("L", (size_px * ss, size_px * ss), 0)
    d = ImageDraw.Draw(big)
    box = [inset_px * ss, inset_px * ss, (size_px - inset_px) * ss - 1, (size_px - inset_px) * ss - 1]
    if outline is None:
        d.rounded_rectangle(box, radius=radius_px * ss, fill=255)
    else:
        d.rounded_rectangle(box, radius=radius_px * ss, outline=255, width=max(1, round(outline * ss)))
    mask = big.resize((size_px, size_px), Image.LANCZOS)
    img = Image.new("RGBA", (size_px, size_px), (255, 255, 255, 0))
    img.putalpha(mask)
    return img


def build_sprites():
    for r in list(range(1, 17)) + [20, 24]:
        logical = 2 * r + 2
        px = logical * DENSITY
        meta = {"type": "nine_slice", "width": logical, "height": logical, "border": r, "stretch_inner": True}
        save(supersampled_round(px, r * DENSITY), f"round/r{r}", meta)
        # hairline (half a GUI pixel = 1 physical pixel at GUI scale 2) and 1px outline
        save(supersampled_round(px, r * DENSITY, 0.25 * DENSITY, outline=0.5 * DENSITY), f"round/o{r}", meta)
        save(supersampled_round(px, r * DENSITY, 0.5 * DENSITY, outline=1.0 * DENSITY), f"round/b{r}", meta)

    # soft drop shadow: nine-slice whose border holds the blur falloff
    for name, blur, radius in [("shadow_sm", 4, 6), ("shadow_lg", 12, 12)]:
        pad = blur * 2
        logical = pad * 2 + radius * 2 + 2
        px = logical * DENSITY
        img = Image.new("L", (px, px), 0)
        d = ImageDraw.Draw(img)
        d.rounded_rectangle([pad * DENSITY, pad * DENSITY, px - pad * DENSITY - 1, px - pad * DENSITY - 1],
                            radius=radius * DENSITY, fill=255)
        img = img.filter(ImageFilter.GaussianBlur(blur * DENSITY / 2))
        rgba = Image.new("RGBA", (px, px), (0, 0, 0, 0))
        rgba.putalpha(img)
        save(rgba, f"shadow/{name}", {"type": "nine_slice", "width": logical, "height": logical,
                                         "border": pad + radius, "stretch_inner": True})

    # gradients (stretched, tinted at draw time)
    w = 64
    fade_h = Image.new("RGBA", (w, 1))
    for x in range(w):
        fade_h.putpixel((x, 0), (255, 255, 255, round(255 * (1 - x / (w - 1)))))
    save(fade_h, "fx/fade_h", {"type": "stretch"})
    fade_v = Image.new("RGBA", (1, w))
    for y in range(w):
        fade_v.putpixel((0, y), (255, 255, 255, round(255 * (1 - y / (w - 1)))))
    save(fade_v, "fx/fade_v", {"type": "stretch"})

    # radial glow
    n = 128
    glow = Image.new("RGBA", (n, n), (255, 255, 255, 0))
    for y in range(n):
        for x in range(n):
            dx, dy = (x - n / 2 + .5) / (n / 2), (y - n / 2 + .5) / (n / 2)
            t = max(0.0, 1 - (dx * dx + dy * dy) ** 0.5)
            glow.putpixel((x, y), (255, 255, 255, round(255 * t * t)))
    save(glow, "fx/glow", {"type": "stretch"})

    # hue spectrum
    import colorsys
    hue = Image.new("RGBA", (256, 1))
    for x in range(256):
        r, g, b = colorsys.hsv_to_rgb(x / 255, 1, 1)
        hue.putpixel((x, 0), (round(r * 255), round(g * 255), round(b * 255), 255))
    save(hue, "fx/hue", {"type": "stretch"})

    # checkerboard for alpha previews, dot grid for the HUD editor
    ch = Image.new("RGBA", (4 * DENSITY, 4 * DENSITY), (58, 58, 66, 255))
    d = ImageDraw.Draw(ch)
    h = 2 * DENSITY
    d.rectangle([0, 0, h - 1, h - 1], fill=(96, 96, 106, 255))
    d.rectangle([h, h, 2 * h - 1, 2 * h - 1], fill=(96, 96, 106, 255))
    save(ch, "fx/checker", {"type": "tile", "width": 4, "height": 4})
    dots = Image.new("RGBA", (16 * DENSITY, 16 * DENSITY), (0, 0, 0, 0))
    d = ImageDraw.Draw(dots)
    d.ellipse([0, 0, DENSITY - 1, DENSITY - 1], fill=(255, 255, 255, 255))
    save(dots, "fx/dots", {"type": "tile", "width": 16, "height": 16})


# --------------------------------------------------------------------------- brand
def build_logo(geist):
    """3434 Client logo: "34" monogram. White mark sprite (tinted tile drawn in game),
    the mod icon and a large standalone PNG."""
    from PIL import ImageFont
    bold = os.path.join(geist, "dist/fonts/geist-sans/Geist-Bold.ttf")

    def mark(size, scale=0.5):
        ss = 4
        big = Image.new("L", (size * ss, size * ss), 0)
        d = ImageDraw.Draw(big)
        font = ImageFont.truetype(bold, round(size * ss * scale))
        text = "34"
        l, t, r, b = d.textbbox((0, 0), text, font=font)
        d.text(((size * ss - (r - l)) / 2 - l, (size * ss - (b - t)) / 2 - t), text, font=font, fill=255)
        return big.resize((size, size), Image.LANCZOS)

    def tile(size):
        ss = 4
        n = size * ss
        grad = Image.new("RGBA", (n, n))
        a, b = (0x8B, 0x5C, 0xF6), (0x3B, 0x82, 0xF6)
        for y in range(n):
            for x in range(0, n, 2):
                t = (x + y) / (2 * n)
                c = tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3)) + (255,)
                grad.putpixel((x, y), c)
                if x + 1 < n: grad.putpixel((x + 1, y), c)
        mask = Image.new("L", (n, n), 0)
        ImageDraw.Draw(mask).rounded_rectangle([0, 0, n - 1, n - 1], radius=n * 0.24, fill=255)
        out = Image.new("RGBA", (n, n), (0, 0, 0, 0))
        out.paste(grad, (0, 0), mask)
        # soft light from the top instead of a hard glossy band
        light = Image.new("L", (n, n), 0)
        for y in range(n):
            v = max(0.0, 1 - y / (n * 0.6))
            ImageDraw.Draw(light).line([(0, y), (n, y)], fill=round(46 * v * v))
        glow = Image.new("RGBA", (n, n), (255, 255, 255, 0))
        glow.putalpha(Image.composite(light, Image.new("L", (n, n), 0), mask))
        out = Image.alpha_composite(out, glow)
        # hairline inner edge
        edge = Image.new("L", (n, n), 0)
        ImageDraw.Draw(edge).rounded_rectangle([0, 0, n - 1, n - 1], radius=n * 0.24, outline=60, width=max(2, n // 128))
        rim = Image.new("RGBA", (n, n), (255, 255, 255, 0))
        rim.putalpha(edge)
        out = Image.alpha_composite(out, rim)
        m = mark(size).resize((n, n), Image.LANCZOS)
        shadow = Image.new("RGBA", (n, n), (20, 10, 60, 0))
        shadow.putalpha(m.filter(ImageFilter.GaussianBlur(n * 0.02)).point(lambda v: v * 0.5))
        out = Image.alpha_composite(out, shadow.transform((n, n), Image.AFFINE, (1, 0, 0, 0, 1, -n * 0.012)))
        textl = Image.new("RGBA", (n, n), (255, 255, 255, 0))
        textl.putalpha(m)
        out = Image.alpha_composite(out, textl)
        return out.resize((size, size), Image.LANCZOS)

    brand = os.path.join(os.path.dirname(__file__), "..", "branding")
    os.makedirs(brand, exist_ok=True)
    source = os.path.join(brand, "3434-client-logo-source.png")
    if os.path.exists(source):
        # the official logo artwork: rounded corners, used everywhere the client shows its logo
        art = Image.open(source).convert("RGBA")
        def rounded(size):
            ss = 4
            img = art.resize((size * ss, size * ss), Image.LANCZOS)
            mask = Image.new("L", img.size, 0)
            ImageDraw.Draw(mask).rounded_rectangle([0, 0, img.width - 1, img.height - 1], radius=img.width * 0.22, fill=255)
            img.putalpha(mask)
            return img.resize((size, size), Image.LANCZOS)
        save(rounded(24 * DENSITY), "brand/logo", {"type": "stretch"})
        rounded(128).save(os.path.join(ROOT, "icon.png"))
        rounded(512).save(os.path.join(brand, "3434-client-logo.png"))
        rounded(1024).save(os.path.join(brand, "3434-client-logo-1024.png"))
    else:
        tile(128).save(os.path.join(ROOT, "icon.png"))
        tile(512).save(os.path.join(brand, "3434-client-logo.png"))
        tile(1024).save(os.path.join(brand, "3434-client-logo-1024.png"))


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    build_fonts(sys.argv[1], sys.argv[2])
    build_sprites()
    build_logo(sys.argv[1])
    print("done")
