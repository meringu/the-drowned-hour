"""What every art script shares: where things are, opening a texture, reading a tileset, enlarging a picture."""
import json, os
from PIL import Image

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
TEX = os.path.join(ROOT, "assets", "textures")
MAP_IMAGES = os.path.join(ROOT, "docs", "maps")
VW, VH = 480, 270  # the game's own screen, before it is scaled up


def T(path):
    """A texture, by its path under assets/textures."""
    return Image.open(os.path.join(TEX, path)).convert("RGBA")


def wang(name):
    """A tileset's tiles by their corners (NW, NE, SW, SE): True where the corner is the "upper" terrain."""
    with open(os.path.join(TEX, "tiles", name + ".json")) as f:
        meta = json.load(f)
    sheet = T(f"tiles/{name}.png")
    return {tuple(m["corners"][k] == "upper" for k in ("NW", "NE", "SW", "SE")):
            sheet.crop((m["x"], m["y"], m["x"] + 16, m["y"] + 16)) for m in meta}


def scale(im, k):
    return im.resize((im.width * k, im.height * k), Image.NEAREST)
