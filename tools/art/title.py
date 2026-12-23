"""The title screen (assets/textures/ui/title.png and logo.png), and the app's icons (web/icon-*.png): Lowmere at night in the
rain, with the dam standing over it. Drawn from the game's own sprites, all in the palette.

The title and buttons sit over the middle (src/title.rs); the town keeps to the bottom and the sides.
"""
import os, random
from PIL import Image, ImageDraw
from build import set_clock
from common import ROOT, T
from palette import NAMED as P, RAMPS

W, H = 640, 320
OUT = os.path.join(ROOT, "assets", "textures", "ui", "title.png")
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]


def gradient(im, stops, x0=0, x1=None):
    """Rows from one palette colour to the next, dithered. stops: (y, colour)."""
    x1, px = im.width if x1 is None else x1, im.load()
    for y in range(stops[0][0], stops[-1][0]):
        k = max(i for i, (y0, _) in enumerate(stops) if y >= y0)
        (y0, a), (y1, b) = stops[k], stops[k + 1]
        for x in range(x0, x1):
            px[x, y] = P[b if BAYER[y % 4][x % 4] < (y - y0) / (y1 - y0) * 16 else a] + (255,)


def night(im, lights, deep=2):
    """Every pixel steps down its ramp, but near a light (x, y, how far)."""
    down = {}
    for ramp in RAMPS.values():
        cols = [P[n] for n, _ in ramp]
        for i, c in enumerate(cols):
            down[c] = [cols[max(0, i - k)] for k in range(deep + 1)]
    out, px = im.copy(), im.load()
    po = out.load()
    for y in range(im.height):
        for x in range(im.width):
            p = px[x, y]
            if p[3] and p[:3] in down:
                far = min((((x - lx) ** 2 + (y - ly) ** 2) ** 0.5 + (2 if (x + y) % 2 else -2)) / r for lx, ly, r in lights)
                po[x, y] = down[p[:3]][0 if far < 1 else min(1, deep) if far < 2 else deep] + (255,)
    return out


def dam(im, y0, y1, x0=0, x1=None):
    """The dam's face across the picture, narrower courses towards the top."""
    d, x1 = ImageDraw.Draw(im), im.width if x1 is None else x1
    d.rectangle((x0, y0, x1, y1), fill=P["shadow"])
    for i, y in enumerate(range(y0 + 6, y1, 7)):
        d.line((x0, y, x1, y), fill=P["ink"])
        for x in range(x0 + (i % 2) * 10, x1, 20):
            d.line((x, y, x, y + 6), fill=P["ink"])
    for x in range(x0 + 20, x1, 72):
        d.rectangle((x, y0 + 4, x + 6, y1), fill=P["slate"])
        d.line((x, y0 + 4, x, y1), fill=P["stone"])
    d.rectangle((x0, y0, x1, y0 + 4), fill=P["slate"])
    d.line((x0, y0, x1, y0), fill=P["stone"])


def rain(im, n, seed=2, length=9, colours=("dusk", "sky", "stone")):
    d, rng = ImageDraw.Draw(im), random.Random(seed)
    for _ in range(n):
        x, y, k = rng.randrange(im.width + 20), rng.randrange(im.height), rng.randrange(4, length)
        d.line((x, y, x - k // 3, y + k), fill=P[rng.choice(colours)] + (255,))


# the town in a row: picture, x from the left, how far its base is above the bottom, and its lit spots (x, up, how far)
TOWN = [("row_house", 6, 34, []), ("inn", 62, 26, [(40, 14, 20), (16, 30, 13), (64, 30, 13)]), ("clock_tower", 152, 34, [(23, 40, 16)]),
        ("post_office", 206, 24, [(44, 14, 16)]), ("police_station", 300, 34, [(38, 22, 14)]), ("surgery", 392, 32, [(40, 58, 14), (40, 12, 10)]),
        ("row_house_b", 484, 26, [(24, 34, 12)]), ("row_house", 540, 34, []), ("inn", 588, 24, [(40, 14, 18), (16, 30, 12)])]
LAMPS = [(140, 12), (284, 12), (474, 12)]


def town(w, h, deep=2, clock=58):
    """Lowmere's houses standing on a strip of ground along the bottom, the tower clock at so many minutes past eleven."""
    layer = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    d.rectangle((0, h - 40, w, h), fill=P["leaf"])
    d.rectangle((0, h - 20, w, h), fill=P["straw"])
    rng = random.Random(4)
    for _ in range(w // 2):
        x, y = rng.randrange(w), rng.randrange(h - 38, h)
        d.line((x, y, x + 1, y), fill=P["moss" if y < h - 20 else "timber"])
    lights = []
    for x in range(-10, w, 46):
        t = T("oak_tree.png" if x % 4 else "pine_tree.png")
        layer.alpha_composite(t, (max(0, x), h - 38 - t.height))
    for n, x, up, spots in sorted(TOWN, key=lambda t: -t[2]):
        spr = T(f"{n}.png" if n == "inn" else f"town/{n}.png")
        if x + spr.width > w:
            continue
        layer.alpha_composite(spr, (x, h - up - spr.height))
        if n == "clock_tower":
            set_clock(layer, x, h - up - spr.height, clock)
        lights += [(x + sx, h - up - sy, r) for sx, sy, r in spots]
    for x, up in LAMPS:
        if x < w - 14:
            spr = T("lamp_post.png")
            layer.alpha_composite(spr, (x, h - up - spr.height))
            lights.append((x + 7, h - up - 26, 24))
    return night(layer, lights, deep)


def backdrop():
    im = Image.new("RGBA", (W, H), P["ink"] + (255,))
    gradient(im, [(0, "ink"), (60, "night"), (118, "dusk")])
    dam(im, 118, 300)
    d = ImageDraw.Draw(im)
    d.line((0, 116, W, 116), fill=P["sky"])  # the reservoir, right at the brim
    d.line((0, 117, W, 117), fill=P["ice"])
    rng = random.Random(9)
    for x in (96, 330, 552):  # where it is coming over
        for y in range(118, 262):
            for k in range(rng.randrange(1, 4)):
                d.point((x + rng.randrange(-3, 4), y), fill=P[rng.choice(("sky", "ice", "dusk"))])
    im.alpha_composite(town(W, H))
    rain(im, 420)
    im.save(OUT)


# ---- the logo -------------------------------------------------------------------------------------------------
# The game's own pixel font, made bold and drawn large here in whole pixels, so the name reads as a logo rather
# than as a sentence blown up: src/title.rs shows assets/textures/ui/logo.png.

LOGO = os.path.join(ROOT, "assets", "textures", "ui", "logo.png")


def text_mask(text, scale, bold):
    import json
    font = Image.open(os.path.join(ROOT, "assets", "textures", "ui", "font.png")).split()[3]
    m = json.load(open(os.path.join(ROOT, "assets", "textures", "ui", "font.json")))
    cw, ch = m["cell"]
    xs, width = [], 0
    for c in text:
        i = ord(c) - m["first"]
        xs.append((width, i))
        width += m["widths"][i] + 1
    mask = Image.new("L", (width, ch), 0)
    for x, i in xs:
        g = font.crop(((i % m["columns"]) * cw, (i // m["columns"]) * ch, (i % m["columns"]) * cw + cw, (i // m["columns"]) * ch + ch))
        mask.paste(255, (x, 0), g)
    mask = mask.crop(mask.getbbox())
    mask = mask.resize((mask.width * scale, mask.height * scale), Image.NEAREST)
    # bold by a pixel after scaling, so the gaps inside W and M stay open
    out = Image.new("L", (mask.width + bold, mask.height), 0)
    for b in range(bold + 1):
        out.paste(255, (b, 0), mask)
    return out


def grow(mask, r):
    out = mask.copy()
    for dx in range(-r, r + 1):
        for dy in range(-r, r + 1):
            if (dx, dy) != (0, 0):
                out.paste(255, (dx, dy), mask)
    return out


def word(text, scale, fills, outline, shadow):
    m = text_mask(text, scale, 1)
    pad = 2
    w, h = m.width + 2 * pad, m.height + 2 * pad + 3
    out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    placed = Image.new("L", (w, h), 0)
    placed.paste(m, (pad, pad))
    edge = grow(placed, 1)
    drop = Image.new("L", (w, h), 0)
    drop.paste(edge, (0, 3), edge)
    out.paste(P[shadow] + (255,), (0, 0), drop)
    out.paste(P[outline] + (255,), (0, 0), edge)
    # the letters in bands, light at the top
    top, bottom = pad, pad + m.height
    for y in range(top, bottom):
        f = (y - top) / max(1, bottom - top)
        colour = fills[min(len(fills) - 1, int(f * len(fills)))]
        row = Image.new("L", (w, h), 0)
        row.paste(placed.crop((0, y, w, y + 1)), (0, y))
        out.paste(P[colour] + (255,), (0, 0), row)
    return out


def logo():
    small = word("THE DROWNED", 3, ["bone", "bone", "ash"], "ink", "ink")
    big = word("HOUR", 5, ["mist", "ice", "sky", "dusk"], "night", "ink")
    w = max(small.width, big.width)
    w += w % 2  # even, so it centres on a whole pixel
    out = Image.new("RGBA", (w, small.height + big.height - 2), (0, 0, 0, 0))
    out.alpha_composite(small, ((w - small.width) // 2, 0))
    out.alpha_composite(big, ((w - big.width) // 2, small.height - 2))
    out.save(LOGO)
    return out


def icons():
    """The clock at two minutes to twelve, under water to its middle."""
    im = Image.new("RGBA", (32, 32), P["night"] + (255,))
    d = ImageDraw.Draw(im)
    d.ellipse((3, 3, 28, 28), fill=P["bone"], outline=P["ink"])
    d.ellipse((4, 4, 27, 27), outline=P["straw"])
    for x, y in ((15, 7), (16, 7), (24, 15), (24, 16), (7, 15), (7, 16)):
        d.point((x, y), fill=P["ink"])
    d.line((16, 17, 15, 6), fill=P["ink"])
    d.line((16, 17, 12, 11), fill=P["ink"], width=2)
    for y in range(18, 32):
        for x in range(32):
            top = 18 + (x // 4 % 2)
            if y == top:
                im.putpixel((x, y), P["ice"] + (255,))
            elif y > top:
                lit = im.getpixel((x, y))[:3] == P["bone"]
                im.putpixel((x, y), P["sky" if lit else "dusk"] + (255,))
    for size in (192, 512):
        im.resize((size, size), Image.NEAREST).convert("RGB").save(os.path.join(ROOT, "web", f"icon-{size}.png"))


def main():
    backdrop()
    logo()
    icons()


if __name__ == "__main__":
    main()
