"""What the pictures drawn in code share: palette colours by name, a blank canvas, an outlined box, saving a texture."""
import os
from PIL import Image, ImageDraw
from common import TEX
from palette import NAMED


def px(name):
    return NAMED[name] + (255,)


def canvas(w, h):
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    return im, ImageDraw.Draw(im)


def box(d, x0, y0, x1, y1, fill, edge="ink", light=None):
    d.rectangle((x0, y0, x1, y1), fill=px(fill), outline=px(edge))
    if light:
        d.line((x0 + 1, y0 + 1, x1 - 1, y0 + 1), fill=px(light))


def save(im, dst):
    path = os.path.join(TEX, dst)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    im.save(path)
