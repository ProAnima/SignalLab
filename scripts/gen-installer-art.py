"""Render the installers' artwork from the brand: the NSIS sidebar and header,
the MSI dialog background and banner.

    python scripts/gen-installer-art.py      # -> src-tauri/installer/*.bmp

Everything it draws with is ProAnima Brand's, as scripts/brand-assets.py copied
it: the tile from src-tauri/icons/icon-1024.png, the colours read from
src/brand/proanima.css, the fonts from src/brand/fonts. Images carry no words
but the product's name and "by ProAnima" (neither is ever translated), because
one installer speaks every language of the interface.

Sizes are the ones the installers draw them at (96 DPI): NSIS's Welcome/Finish
sidebar 164x314 and page header 150x57, WiX's dialog 493x312 (artwork on the
left 164 px, where the dialog has no text) and banner 493x58 (title text on the
left, so the art stays right). Both tools want 24-bit BMP.

A build-time tool (Pillow + numpy); its output is committed.
"""

import os
import re

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "src-tauri", "installer")
MARK = os.path.join(ROOT, "src-tauri", "icons", "icon-1024.png")
BRAND = os.path.join(ROOT, "src", "brand")
PRODUCT = "signal-lab"
SS = 4  # supersampling


def tokens():
    """The dark theme's tokens and the product's accents, from the brand's stylesheet."""
    with open(os.path.join(BRAND, "proanima.css"), encoding="utf-8") as file:
        css = file.read()
    found = dict(re.findall(r"(--pa-[\w-]+):\s*(#[0-9A-Fa-f]{6})\s*;", css[: css.index("}")]))
    product = re.search(r'\[data-product="%s"\]\s*\{([^}]*)\}' % PRODUCT, css).group(1)
    found.update(re.findall(r"(--pa-[\w-]+):\s*(#[0-9A-Fa-f]{6})\s*;", product))
    aura = float(re.search(r"--pa-aura-alpha:\s*([\d.]+)", css).group(1))
    return {name: tuple(int(value[i : i + 2], 16) for i in (1, 3, 5)) for name, value in found.items()}, aura


PA, AURA = tokens()
CANVAS = PA["--pa-canvas"]
TEXT = PA["--pa-ink"]
DIM = PA["--pa-muted"]
ACCENT = PA["--pa-accent-dark"]
ACCENT_ON_WHITE = PA["--pa-accent-light"]  # the accent of the light theme: dark enough for white
INK = PA["--pa-canvas"]  # text on white


def font(family, weight, size):
    """A weight of one of the brand's variable fonts: Sora for names, Inter for text."""
    face = ImageFont.truetype(os.path.join(BRAND, "fonts", family + ".ttf"), size)
    axes = []
    for axis in face.get_variation_axes():
        name = axis["name"].decode() if isinstance(axis["name"], bytes) else axis["name"]
        axes.append(weight if name.lower() == "weight" else axis["default"])
    face.set_variation_by_axes(axes)
    return face


def mark(size):
    return Image.open(MARK).convert("RGBA").resize((size, size), Image.LANCZOS)


def flat(width, height, color):
    return np.full((height, width, 3), color, np.float32)


def aura(rgb, cx, cy, radius, color, strength):
    """The one glow the brand allows: the aura behind the mark."""
    h, w = rgb.shape[:2]
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    d = np.sqrt((x - cx) ** 2 + (y - cy) ** 2) / radius
    a = (np.clip(1 - d, 0, 1) ** 2 * strength)[:, :, None]
    return rgb * (1 - a) + np.array(color, np.float32) * a


def dots(rgb, step, color, alpha):
    """The experiment canvas's dot grid, faint."""
    out = rgb.copy()
    for y in range(step // 2, rgb.shape[0], step):
        for x in range(step // 2, rgb.shape[1], step):
            out[y, x] = out[y, x] * (1 - alpha) + np.array(color, np.float32) * alpha
    return out


def pulse(width, height, y, color):
    """A scope trace: flat, the mark's spike, flat."""
    layer = Image.new("RGBA", (width * SS, height * SS), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    span = width - 28
    shape = [(0, 0), (0.30, 0), (0.38, -0.55), (0.48, 0.75), (0.56, -0.30), (0.62, 0), (1, 0)]
    pts = [((14 + span * fx) * SS, (y + fy * 22) * SS) for fx, fy in shape]
    d.line(pts, fill=color + (255,), width=2 * SS, joint="curve")
    return layer.resize((width, height), Image.LANCZOS)


def centered(draw, center_x, y, text, face, fill):
    draw.text((center_x - draw.textlength(text, font=face) / 2, y), text, font=face, fill=fill)


def dark_panel(width, height):
    """The sidebar: the brand's ground, the tile with its aura, the name, a trace, the studio."""
    rgb = flat(width, height, CANVAS)
    rgb = aura(rgb, width / 2, 74, 120, ACCENT, AURA)
    rgb = dots(rgb, 12, TEXT, 0.05)
    img = Image.fromarray(rgb.clip(0, 255).astype(np.uint8), "RGB").convert("RGBA")
    m = mark(72)
    img.alpha_composite(m, ((width - 72) // 2, 38))
    big = img.resize((width * SS, height * SS), Image.LANCZOS)
    d = ImageDraw.Draw(big)
    centered(d, width * SS / 2, 124 * SS, "Signal Lab", font("Sora", 700, 20 * SS), TEXT)
    centered(d, width * SS / 2, (height - 30) * SS, "by ProAnima", font("Inter", 600, 10 * SS), DIM)
    img = big.resize((width, height), Image.LANCZOS)
    img.alpha_composite(pulse(width, height, height * 0.70, ACCENT))
    return img.convert("RGB")


def nsis_header():
    """On the white header of every inner page, left of the page's title."""
    w, h = 150, 57
    img = Image.new("RGBA", (w * SS, h * SS), (255, 255, 255, 255))
    m = mark(34 * SS)
    img.alpha_composite(m, (10 * SS, (h - 34) // 2 * SS))
    d = ImageDraw.Draw(img)
    d.text((52 * SS, 19 * SS), "Signal Lab", font=font("Sora", 700, 14 * SS), fill=INK)
    return img.resize((w, h), Image.LANCZOS).convert("RGB")


def wix_dialog():
    """Welcome and finish dialogs: the panel on the left, white where the text goes."""
    w, h, left = 493, 312, 164
    img = Image.new("RGB", (w, h), (255, 255, 255))
    img.paste(dark_panel(left, h), (0, 0))
    return img


def wix_banner():
    """Inner dialogs: the title is on the left, so the tile sits on the right, over a line of the accent."""
    w, h = 493, 58
    img = Image.new("RGBA", (w, h), (255, 255, 255, 255))
    img.alpha_composite(mark(38), (w - 38 - 12, (h - 38) // 2))
    ImageDraw.Draw(img).rectangle((0, h - 2, w - 1, h - 1), fill=ACCENT_ON_WHITE + (255,))
    return img.convert("RGB")


def main():
    os.makedirs(OUT, exist_ok=True)
    for name, image in (
        ("nsis-sidebar.bmp", dark_panel(164, 314)),
        ("nsis-header.bmp", nsis_header()),
        ("wix-dialog.bmp", wix_dialog()),
        ("wix-banner.bmp", wix_banner()),
    ):
        path = os.path.join(OUT, name)
        image.save(path, "BMP")
        print(f"wrote {os.path.relpath(path, ROOT)} ({image.width}x{image.height})")


if __name__ == "__main__":
    main()
