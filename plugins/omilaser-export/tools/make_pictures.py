#!/usr/bin/env python3
"""Makes OmiLaser Export's listing pictures, both from real output, into publish/images/:

- omilaser-export-landscape.png: the rover sample (plugin-tests/rover.sc) exported headless as a
  laser SVG on a 230 mm wide sheet, drawn by Inkscape, its strokes drawn thicker than the file's
  0.1 mm so they read at the picture's size (the geometry is the file's);
- laser-parts-in-solidcraft.png: SolidCraft's own snapshot of the design it came from.

Run it after ./build.sh --plugin omilaser-export:

    python3 plugins/omilaser-export/tools/make_pictures.py

Needs Pillow, Inkscape (INKSCAPE, else its usual place) and solidcraft-cli (SOLIDCRAFT_CLI, else on
the PATH)."""
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / "tools"))  # the workspace's tools/
from plugin_tests import CLI, PluginTests, cmd  # noqa: E402

INKSCAPE = os.environ.get("INKSCAPE") or shutil.which("inkscape") or r"C:\Program Files\Inkscape\bin\inkscape.com"
OUT = HERE.parent / "publish" / "images"
DESIGN = HERE.parent / "plugin-tests" / "rover.sc"


def frame(img, size=(1600, 1200), fill=0.86, background=(255, 255, 255)):
    """`img` scaled to fill `fill` of a 4:3 picture, centred on `background`."""
    img = img.convert("RGBA")
    k = min(size[0] * fill / img.width, size[1] * fill / img.height)
    img = img.resize((round(img.width * k), round(img.height * k)), Image.LANCZOS)
    canvas = Image.new("RGBA", size, background + (255,))
    canvas.alpha_composite(img, ((size[0] - img.width) // 2, (size[1] - img.height) // 2))
    return canvas.convert("RGB")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="omilaser-export-pictures-"))
    try:
        tests = PluginTests("omilaser-export")
        svg = work / "rover.svg"
        tests.run([cmd("file.export", path=str(svg), format="omilaser-export.svg", options={"sheet_width": 230, "sheet_height": 300, "gap": 4})], design_in=DESIGN)
        tests.close()
        thick = work / "rover-thick.svg"
        thick.write_text(re.sub(r'stroke-width="0\.1"', 'stroke-width="0.45"', svg.read_text(encoding="utf-8")), encoding="utf-8")
        drawing = work / "rover.png"
        subprocess.run([INKSCAPE, str(thick), "--export-type=png", f"--export-filename={drawing}", "--export-width=2400",
                        "--export-background=white", "--export-background-opacity=1"], check=True, capture_output=True)
        frame(Image.open(drawing)).save(OUT / "omilaser-export-landscape.png", optimize=True)
        shot = work / "rover-snapshot.png"
        subprocess.run([CLI, "snapshot", str(DESIGN), "--out", str(shot), "--width", "2400", "--height", "1800", "--view", "iso", "--no-grid", "--no-axes", "--transparent"],
                       check=True, capture_output=True)
        parts = Image.open(shot).convert("RGBA")
        parts = parts.crop(parts.getbbox())
        frame(parts, background=(236, 240, 245)).save(OUT / "laser-parts-in-solidcraft.png", optimize=True)
        for p in sorted(OUT.glob("*.png")):
            print(p.name, Image.open(p).size)
    finally:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
