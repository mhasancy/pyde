"""Draws the PyDE app icon and writes it to crates/pyde-app/resources.

The mark is a white "P" with a yellow dot on a blue tile, the blue of the
Run button. It is drawn from simple shapes rather than a font, so the same
script gives the same pixels on every machine. Run it again after changing
a shape or a colour:

    python tools/make_icon.py

It writes pyde.ico, which the Windows build embeds as the window and file
icon, and pyde.png, which the About dialog shows.
"""

import struct
import zlib
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "crates" / "pyde-app" / "resources"

# The sizes Windows asks for in Explorer, the taskbar, Alt+Tab and at each
# display scale from 100 % to 300 %.
ICO_SIZES = [16, 20, 24, 32, 40, 48, 64, 96, 256]
PNG_SIZE = 256

TOP = (0x2B, 0x7F, 0xE4)
BOTTOM = (0x03, 0x52, 0xB0)
WHITE = (0xFF, 0xFF, 0xFF)
YELLOW = (0xFF, 0xC8, 0x3D)


def in_rounded_rect(x, y, x0, y0, x1, y1, r):
    dx = max(x0 + r - x, 0.0, x - (x1 - r))
    dy = max(y0 + r - y, 0.0, y - (y1 - r))
    return x0 <= x <= x1 and y0 <= y <= y1 and dx * dx + dy * dy <= r * r


def in_circle(x, y, cx, cy, r):
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r


def sample(x, y):
    """The colour at a point of the unit square, or None outside the tile."""
    if not in_rounded_rect(x, y, 0.04, 0.04, 0.96, 0.96, 0.22):
        return None
    if in_circle(x, y, 0.655, 0.715, 0.068):
        return YELLOW
    stem = in_rounded_rect(x, y, 0.30, 0.24, 0.43, 0.78, 0.065)
    bowl = in_rounded_rect(x, y, 0.30, 0.24, 0.72, 0.60, 0.18)
    hole = in_rounded_rect(x, y, 0.43, 0.37, 0.59, 0.47, 0.05)
    if stem or (bowl and not hole):
        return WHITE
    t = (y - 0.04) / 0.92
    return tuple(round(a + (b - a) * t) for a, b in zip(TOP, BOTTOM))


def render(size):
    """RGBA rows, each pixel averaged from a grid of samples."""
    grid = 8 if size <= 64 else 4
    rows = []
    for py in range(size):
        row = bytearray()
        for px in range(size):
            red = green = blue = covered = 0
            for sy in range(grid):
                for sx in range(grid):
                    x = (px + (sx + 0.5) / grid) / size
                    y = (py + (sy + 0.5) / grid) / size
                    colour = sample(x, y)
                    if colour is not None:
                        red += colour[0]
                        green += colour[1]
                        blue += colour[2]
                        covered += 1
            if covered:
                row += bytes(
                    (
                        round(red / covered),
                        round(green / covered),
                        round(blue / covered),
                        round(255 * covered / grid**2),
                    )
                )
            else:
                row += bytes(4)
        rows.append(bytes(row))
    return rows


def png(size):
    rows = render(size)
    raw = b"".join(b"\x00" + row for row in rows)

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def ico(images):
    """An icon file holding each size as a PNG, as Windows Vista and later read."""
    directory = struct.pack("<HHH", 0, 1, len(images))
    offset = 6 + 16 * len(images)
    data = b""
    for size, image in images:
        side = 0 if size >= 256 else size
        directory += struct.pack("<BBBBHHII", side, side, 0, 0, 1, 32, len(image), offset)
        offset += len(image)
        data += image
    return directory + data


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    images = [(size, png(size)) for size in ICO_SIZES]
    (OUT / "pyde.ico").write_bytes(ico(images))
    (OUT / "pyde.png").write_bytes(dict(images)[PNG_SIZE])
    print(f"wrote {OUT / 'pyde.ico'} and {OUT / 'pyde.png'}")


if __name__ == "__main__":
    main()
