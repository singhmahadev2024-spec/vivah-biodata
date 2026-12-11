#!/usr/bin/env bash
# Regenerates crates/biodata-app/assets/thumbs/*.webp (needs Python + Pillow + Playwright/Chromium).
set -euo pipefail
cd "$(dirname "$0")/.."
T=$(mktemp -d)
python3 - "$T/avatar.png" <<'PY'
import sys
from PIL import Image, ImageDraw
im = Image.new("RGB", (150, 200), (226, 219, 208)); d = ImageDraw.Draw(im)
d.ellipse((47, 38, 103, 100), fill=(170, 160, 150)); d.ellipse((12, 112, 138, 260), fill=(170, 160, 150))
im.save(sys.argv[1])
PY
cargo run -q -p biodata-core --example thumbs -- "$T/html" "$T/avatar.png"
python3 - "$T/html" crates/biodata-app/assets/thumbs <<'PY'
import sys, glob, os, io
from playwright.sync_api import sync_playwright
from PIL import Image
src, dst = sys.argv[1:3]
with sync_playwright() as p:
    b = p.chromium.launch(); pg = b.new_page(viewport={"width": 794, "height": 1123}, device_scale_factor=0.55)
    for f in sorted(glob.glob(src + "/*.html")):
        pg.goto("file://" + f); pg.wait_for_timeout(400)
        png = pg.screenshot(clip={"x": 0, "y": 0, "width": 794, "height": 1123})
        Image.open(io.BytesIO(png)).convert("RGB").save(os.path.join(dst, os.path.basename(f)[:-5] + ".webp"), quality=74, method=6)
    b.close()
PY
ls -la crates/biodata-app/assets/thumbs | head -30
