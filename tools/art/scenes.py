"""The full-screen pictures behind the talk box and the endings (480 x 270): assets/textures/scenes/."""
import math, os, random
from PIL import Image, ImageDraw
from common import TEX, VH, VW, T
from palette import NAMED as P
from title import dam, gradient, night, rain, town


def save(im, name):
    os.makedirs(os.path.join(TEX, "scenes"), exist_ok=True)
    im.convert("RGB").save(os.path.join(TEX, "scenes", name + ".png"))


def flood():
    """The water coming over the town: a black wall with a white edge, and the clock tower still standing in front of it."""
    im = Image.new("RGBA", (VW, VH), P["ink"] + (255,))
    gradient(im, [(0, "ink"), (90, "night"), (VH, "dusk")])
    d, rng = ImageDraw.Draw(im), random.Random(5)
    crest = [round(62 + 16 * math.sin(x / 47 + 1) + 7 * math.sin(x / 13) + x * 0.09) for x in range(VW)]
    for x in range(VW):
        for y in range(crest[x], VH):
            k = y - crest[x]
            streak = (x * 3 + y * 2 + int(9 * math.sin(y / 17))) % 23
            c = "bone" if k < 3 else "mist" if k < 7 and (x + y) % 2 else "ice" if k < 12 and (x + y) % 3 else \
                "sky" if streak < 2 and k < 90 else "dusk" if streak < 7 else "night"
            im.putpixel((x, y), P[c] + (255,))
        for _ in range(3):  # spray
            y = crest[x] - int(abs(rng.gauss(0, 9)))
            if rng.random() < 0.35 and y > 0:
                im.putpixel((x, y), P[rng.choice(("bone", "mist", "ice"))] + (255,))
    im.alpha_composite(town(VW, VH - 40), (0, 0))
    for x in range(VW):  # and already in the street
        top = 206 + round(3 * math.sin(x / 9) + 2 * math.sin(x / 4))
        for y in range(top, VH):
            c = "bone" if y == top else "ice" if y < top + 3 else "sky" if (x + 2 * y) % 17 < 2 else "dusk" if (x + y) % 9 < 4 else "night"
            im.putpixel((x, y), P[c] + (255,))
    rain(im, 260)
    save(im, "flood")


def midnight():
    """The rain has stopped: stars, a moon, and the town with its lamps lit."""
    im = Image.new("RGBA", (VW, VH), P["ink"] + (255,))
    gradient(im, [(0, "ink"), (50, "night"), (130, "dusk"), (VH, "sky")])
    d, rng = ImageDraw.Draw(im), random.Random(8)
    for _ in range(120):
        d.point((rng.randrange(VW), int(rng.random() ** 1.5 * 110)), fill=P[rng.choice(("bone", "ash", "mist", "stone"))])
    d.ellipse((366, 24, 398, 56), fill=P["bone"], outline=P["mist"])
    for x, y, s in ((374, 32, 4), (386, 44, 3), (376, 47, 2)):
        d.ellipse((x - s, y - s, x + s, y + s), fill=P["ash"])
    dam(im, 128, 250)
    d.rectangle((300, 150, 318, 250), fill=P["sky"])  # the sluice, running
    for y in range(150, 250):
        for x in range(300, 319):
            if (x * 5 + y) % 7 < 3:
                im.putpixel((x, y), P["mist" if (x + y) % 2 else "ice"] + (255,))
    im.alpha_composite(town(VW, VH, deep=1, clock=60))
    save(im, "midnight")


def train():
    """The night train standing in the cutting, its lamps on the water over the line."""
    im = Image.new("RGBA", (VW, VH), P["ink"] + (255,))
    gradient(im, [(0, "ink"), (90, "night"), (VH, "dusk")])
    d, rng = ImageDraw.Draw(im), random.Random(6)
    for x in range(VW):  # the sides of the cutting
        d.line((x, round(96 - x * 0.05 + 6 * math.sin(x / 31)), x, VH), fill=P["pine"])
        d.line((x, round(150 + 4 * math.sin(x / 23)), x, VH), fill=P["ink"])
    for x in range(0, VW, 34):
        t = night(T("pine_tree.png"), [(-99, -99, 1)])
        im.alpha_composite(t, (x + rng.randrange(8), round(100 - x * 0.05 + 6 * math.sin(x / 31)) - t.height + 4))
    y = 206
    for i, x in enumerate((258, 366)):  # two coaches
        d.rectangle((x, y - 52, x + 102, y - 10), fill=P["wine"], outline=P["ink"])
        d.rectangle((x - 2, y - 57, x + 104, y - 52), fill=P["slate"], outline=P["ink"])
        d.line((x + 1, y - 22, x + 101, y - 22), fill=P["amber"])
        for w in range(x + 8, x + 94, 16):
            d.rectangle((w, y - 46, w + 9, y - 30), fill=P["gold"], outline=P["bark"])
        for w in (x + 14, x + 30, x + 74, x + 90):
            d.ellipse((w - 7, y - 13, w + 7, y + 1), fill=P["slate"], outline=P["ink"])
    # the engine, facing left
    d.rectangle((108, y - 44, 212, y - 12), fill=P["moss"], outline=P["ink"])
    d.line((110, y - 40, 210, y - 40), fill=P["leaf"])
    for x in (130, 158, 186):
        d.line((x, y - 43, x, y - 13), fill=P["straw"])
    d.rectangle((210, y - 66, 250, y - 10), fill=P["moss"], outline=P["ink"])
    d.rectangle((206, y - 71, 254, y - 66), fill=P["slate"], outline=P["ink"])
    d.rectangle((218, y - 58, 238, y - 42), fill=P["amber"], outline=P["ink"])
    d.rectangle((102, y - 48, 110, y - 8), fill=P["slate"], outline=P["ink"])
    d.rectangle((118, y - 66, 130, y - 44), fill=P["slate"], outline=P["ink"])
    d.rectangle((115, y - 69, 133, y - 65), fill=P["stone"], outline=P["ink"])
    d.ellipse((160, y - 54, 176, y - 38), fill=P["straw"], outline=P["ink"])
    for x, r in ((124, 8), (150, 13), (180, 13), (228, 10)):
        d.ellipse((x - r, y - 2 * r, x + r, y), fill=P["slate"], outline=P["ink"])
        d.ellipse((x - 2, y - r - 2, x + 2, y - r + 2), fill=P["brick"])
    d.line((150, y - 12, 180, y - 12), fill=P["ash"], width=2)
    d.polygon([(102, y - 8), (88, y + 1), (104, y + 1)], fill=P["brick"], outline=P["ink"])
    for k in range(70):  # steam
        x, sy, r = 126 + k * 2 + rng.randrange(-6, 7), y - 72 - int(k * 0.9) + rng.randrange(-6, 7), rng.randrange(3, 8)
        if k % 3 == 0:
            d.ellipse((x - r, sy - r, x + r, sy + r), fill=P["stone" if k > 30 else "ash"])
    for x in range(102):  # its lamp
        half = (102 - x) * 0.22 + 2
        for yy in range(int(y - 40 - half), int(y - 40 + half)):
            if (x + yy) % 2 == 0 and 0 <= yy < VH:
                im.putpixel((x, yy), P["gold" if x > 84 else "sand" if x > 40 else "straw"] + (255,))
    d.ellipse((96, y - 44, 104, y - 36), fill=P["gold"], outline=P["ink"])
    above = im.copy()  # the water over the line, with everything upside down in it
    for yy in range(y + 1, VH):
        for x in range(VW):
            sx = min(VW - 1, max(0, x + round(2 * math.sin(yy * 1.3))))
            c = above.getpixel((sx, max(0, 2 * y - yy)))
            im.putpixel((x, yy), P["ice"] + (255,) if yy == y + 1 and x % 7 < 4 else c if (x + yy) % 2 else P["night"] + (255,))
    rain(im, 200)
    save(im, "train")


def main():
    for draw in (flood, midnight, train):
        draw()


if __name__ == "__main__":
    main()
