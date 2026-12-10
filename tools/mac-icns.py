#!/usr/bin/env python3
"""Make assets/mochi.icns, the macOS app icon, from assets/mochi.svg.

The tile is drawn at 824 of 1024 pixels, centred, as Apple's icon grid has it (so it
sits with the other icons in the Dock), at every size an .icns holds, each as PNG.
Needs rsvg-convert. Run from the repository: tools/mac-icns.py
"""
import os
import struct
import subprocess
import sys
import tempfile

SIZES = [("icp4", 16), ("icp5", 32), ("icp6", 64), ("ic07", 128), ("ic08", 256), ("ic09", 512), ("ic10", 1024),
         ("ic11", 32), ("ic12", 64), ("ic13", 256), ("ic14", 512)]


def png(svg, size, tmp):
    inner = max(1, round(size * 824 / 1024))
    out = os.path.join(tmp, f"{size}.png")
    if not os.path.exists(out):
        # rsvg-convert draws the tile; magick pads it to the full canvas.
        tile = os.path.join(tmp, f"tile{size}.png")
        subprocess.run(["rsvg-convert", "-w", str(inner), "-h", str(inner), "-o", tile, svg], check=True)
        subprocess.run(["magick", tile, "-background", "none", "-gravity", "center", "-extent", f"{size}x{size}", out], check=True)
    with open(out, "rb") as f:
        return f.read()


def main():
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    svg = os.path.join(root, "assets", "mochi.svg")
    with tempfile.TemporaryDirectory() as tmp:
        body = b"".join(t.encode() + struct.pack(">I", 8 + len(d)) + d for t, d in ((t, png(svg, s, tmp)) for t, s in SIZES))
    data = b"icns" + struct.pack(">I", 8 + len(body)) + body
    with open(os.path.join(root, "assets", "mochi.icns"), "wb") as f:
        f.write(data)
    print(f"assets/mochi.icns: {len(data)} bytes", file=sys.stderr)


if __name__ == "__main__":
    main()
