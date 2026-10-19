"""Write the flat desktop icons. Run from the repo root: python assets/make-icons.py."""

import pathlib
import shutil
import subprocess
import tempfile

here = pathlib.Path(__file__).resolve().parent
root = here.parent
icons = root / "src-tauri" / "icons"
pnpm = shutil.which("pnpm") or "pnpm"

BODY = """  <rect width="1024" height="1024" rx="256" fill="#0b6a83"/>
  <g fill="none" stroke="#fff" stroke-width="104" stroke-linecap="round" stroke-linejoin="round">
    <path d="M288 328l208 184-208 184"/>
    <path d="M584 696h184"/>
  </g>
"""
SVG = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">\n'
(here / "app-icon.svg").write_text(SVG + BODY + "</svg>\n", encoding="utf-8")
# The Dock expects the artwork to occupy 824 pixels of its 1024-pixel canvas.
(here / "app-icon-macos.svg").write_text(
    SVG + '  <g transform="translate(100 100) scale(0.8046875)">\n' + BODY + "  </g>\n</svg>\n",
    encoding="utf-8",
)

with tempfile.TemporaryDirectory(prefix=".icons-", dir=here) as tmp:
    output = pathlib.Path(tmp)
    subprocess.run([pnpm, "tauri", "icon", str(here / "app-icon.svg"), "-o", tmp],
                   check=True, cwd=root)
    for icon in output.iterdir():
        if icon.is_file():
            shutil.copy(icon, icons / icon.name)
    subprocess.run([pnpm, "tauri", "icon", str(here / "app-icon-macos.svg"), "-o", tmp],
                   check=True, cwd=root)
    shutil.copy(output / "icon.icns", icons / "icon.icns")
shutil.copy(here / "app-icon.svg", root / "public" / "pyde.svg")
