"""Review sheets: every picture in the game, enlarged on plain magenta with yourself beside it, so that a cut edge, ground
baked into a picture, a stray pixel or a wrong scale shows. `review.py <out folder>`; docs/art.md ("By eye") has the
list to look for."""
import glob
import os
import sys

from PIL import Image, ImageDraw

TEX = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../assets/textures")
W, H = 1500, 1400


def sheets(out):
    you = Image.open(f"{TEX}/town/characters/inspector_south.png").convert("RGBA")
    for folder in ["."] + sorted(d for d in os.listdir(TEX) if os.path.isdir(f"{TEX}/{d}") and d not in ("ui", "tiles")):
        files = sorted(glob.glob(f"{TEX}/{folder}/*.png")) + sorted(glob.glob(f"{TEX}/{folder}/characters/*_south.png"))
        items = [(f, Image.open(f).convert("RGBA")) for f in files if "flash" not in f and "plate_" not in f]
        items = [("YOU", you)] + sorted(items, key=lambda t: t[1].height)
        page, n = None, 0
        for f, im in items:
            k = 4 if max(im.size) <= 180 else 1
            im = im.resize((im.width * k, im.height * k), 0)
            cell = max(im.width, 110) + 10
            if page is None or x + cell > W:
                if page is not None:
                    x, y, row = 0, y + row + 18, 0
                if page is None or y + im.height + 14 > H:
                    if page is not None:
                        page.save(f"{out}/{folder.replace(".", "shared")}-{n}.png")
                    page, n, x, y, row = Image.new("RGB", (W, H), (255, 0, 255)), n + 1, 0, 0, 0
                    draw = ImageDraw.Draw(page)
            page.paste(im, (x, y + 12), im)
            draw.text((x, y), os.path.basename(f)[:-4], fill=(255, 255, 255))
            x, row = x + cell, max(row, im.height)
        page.crop((0, 0, W, min(H, y + row + 16))).save(f"{out}/{folder.replace(".", "shared")}-{n}.png")


if __name__ == "__main__":
    os.makedirs(sys.argv[1], exist_ok=True)
    sheets(sys.argv[1])
