"""Walk cycles for 8-direction PixelLab characters: download a character's walking animation, then pack it into
one sheet the game steps through.

python3 tools/art/walks.py                          packs yours and Wren's
python3 tools/art/walks.py <character id> <name>    downloads that walk first (make the animation with PixelLab's
                                                    /characters/animations, template_animation_id "walking")

The frames are art/pixellab/town/characters/<name>_walk/<direction>_<frame>.png (as drawn, 48 px); the sheet is
assets/textures/town/characters/<name>_walk.png: one row per direction in DIRS order, one 32 px column a frame,
cropped so the feet land where they do in the standing sprites (<name>_<direction>.png).
"""
import os, sys
from PIL import Image
from common import ROOT, TEX

CHARACTERS = os.path.join(ROOT, "art", "pixellab", "town", "characters")
# the row order src/follow.rs reads the sheet in
DIRS = ["south", "south-west", "west", "north-west", "north", "north-east", "east", "south-east"]
SIZE = 32

def fetch(cid, folder):
    from characters import get, download
    os.makedirs(folder, exist_ok=True)
    for a in get(f"/characters/{cid}")["animations"]:
        if a["animation_type"] != "walking":
            continue
        for d in a["directions"]:
            for i, url in enumerate(d["frames"]):
                download(url, os.path.join(folder, f"{d['direction']}_{i}.png"))

# whose walk gets steady_heads
STEADY = {"inspector", "wren"}
# rows from the top that hold the head (hair and face); the shoulders start below
HEAD_ROWS = 14

def steady_heads(sheet):
    """Every frame of a row gets the row's first frame's head, so the head holds still while the legs walk (PixelLab
    redraws the head a little differently in every frame, which reads as a wobble)."""
    for r in range(sheet.height // SIZE):
        head = sheet.crop((0, r * SIZE, SIZE, r * SIZE + HEAD_ROWS))
        for i in range(1, sheet.width // SIZE):
            box = (i * SIZE, r * SIZE, (i + 1) * SIZE, r * SIZE + HEAD_ROWS)
            if sheet.crop(box).tobytes() != head.tobytes():
                sheet.paste(head, box[:2])

def pack(name, folder, standing):
    frames = {d: sorted((f for f in os.listdir(folder) if f.startswith(d + "_") and f[len(d) + 1:-4].isdigit()),
                        key=lambda f: int(f[len(d) + 1:-4])) for d in DIRS}
    n = min(len(v) for v in frames.values())
    sheet = Image.new("RGBA", (SIZE * n, SIZE * len(DIRS)))
    for r, d in enumerate(DIRS):
        stand = Image.open(os.path.join(standing, f"{name}_{d}.png")).convert("RGBA").getbbox()
        first = Image.open(os.path.join(folder, frames[d][0])).convert("RGBA")
        box = first.getbbox()
        # line the feet (bottom) and the middle up with the standing sprite
        dx = (box[0] + box[2]) // 2 - (stand[0] + stand[2]) // 2
        dy = box[3] - stand[3]
        for i, f in enumerate(frames[d][:n]):
            im = Image.open(os.path.join(folder, f)).convert("RGBA").crop((dx, dy, dx + SIZE, dy + SIZE))
            sheet.alpha_composite(im, (SIZE * i, SIZE * r))
    if name in STEADY:
        steady_heads(sheet)
    sheet.save(os.path.join(standing, f"{name}_walk.png"))


def main():
    for name in ("inspector", "wren"):
        pack(name, os.path.join(CHARACTERS, f"{name}_walk"), os.path.join(TEX, "town", "characters"))


if __name__ == "__main__":
    if len(sys.argv) > 2:
        fetch(sys.argv[1], os.path.join(CHARACTERS, f"{sys.argv[2]}_walk"))
    main()
