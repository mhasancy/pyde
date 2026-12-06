"""Draws the two pictures the Windows installer wizard shows.

    python tools/make_installer_art.py

The wizard wants BMP files: a tall panel for the first and last pages and a
small badge for the others. Each is drawn at 2x so it stays sharp on a
high-DPI screen; Inno Setup picks the size that fits.
"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

root = Path(__file__).resolve().parent.parent
resources = root / "crates/pyde-app/resources"
fonts = root / "crates/pyde-app/assets/fonts"
out = root / "packaging/windows"
icon = Image.open(resources / "pyde.png").convert("RGBA")


def font(size, bold=False):
    name = "InterVariable.ttf"
    f = ImageFont.truetype(str(next(fonts.glob(name))), size)
    try:
        f.set_variation_by_name("Bold" if bold else "Regular")
    except Exception:
        pass
    return f


def gradient(w, h, top, bottom):
    img = Image.new("RGB", (w, h))
    d = ImageDraw.Draw(img)
    for y in range(h):
        t = y / (h - 1)
        d.line([(0, y), (w, y)], fill=tuple(round(a + (b - a) * t) for a, b in zip(top, bottom)))
    return img


def panel(scale):
    w, h = 164 * scale, 314 * scale
    img = gradient(w, h, (30, 86, 190), (16, 52, 128))
    d = ImageDraw.Draw(img)
    size = 84 * scale
    badge = icon.resize((size, size), Image.LANCZOS)
    img.paste(badge, ((w - size) // 2, 52 * scale), badge)
    d.text((w // 2, 160 * scale), "PyDE", font=font(30 * scale, True), fill="white", anchor="mm")
    d.text((w // 2, 188 * scale), "Python IDE for beginners", font=font(10 * scale), fill=(214, 228, 250), anchor="mm")
    return img


def small(scale):
    w, h = 55 * scale, 58 * scale
    img = Image.new("RGB", (w, h), "white")
    size = 40 * scale
    badge = icon.resize((size, size), Image.LANCZOS)
    img.paste(badge, ((w - size) // 2, (h - size) // 2), badge)
    return img


for n, k in (("", 1), ("@2x", 2)):
    panel(k).save(out / f"wizard-large{n}.bmp")
    small(k).save(out / f"wizard-small{n}.bmp")
print("wrote", out)
