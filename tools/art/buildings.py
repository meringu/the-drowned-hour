"""Every building, drawn from one kit so that they belong to one town: a front wall facing you, the roof seen a little from above, and
the same door, windows and storeys everywhere. A new building is a new list of parts, never a new size of door."""
from PIL import Image
from draw import box, canvas, px, save

DOOR_W, DOOR_H = 16, 30  # a person is 26 px tall
STOREY, UPPER = 36, 28   # the ground floor and any floor over it
ROOF = 26
MARGIN = 4               # the eaves stick out this far, and one clear pixel beyond them

WALLS = {  # face, joint, light
    "brick": ("brick", "wine", "flame"), "stone": ("stone", "slate", "ash"), "sandstone": ("straw", "timber", "sand"),
    "render": ("bone", "ash", "bone"), "blue": ("mist", "ash", "bone")}
ROOFS = {"slate": ("slate", "shadow", "stone"), "tile": ("brick", "wine", "flame")}


def wall(d, x0, y0, x1, y1, kind):
    face, joint, light = WALLS[kind]
    d.rectangle((x0, y0, x1, y1), fill=px(face))
    if kind == "render":  # smooth, with a shaded foot
        d.rectangle((x0, y1 - 4, x1, y1), fill=px(joint))
    else:
        course, length = (4, 8) if kind == "brick" else (6, 12)
        for i, y in enumerate(range(y0 + course - 1, y1, course)):
            for x in range(x0 + 2 + (i % 2) * (length // 2), x1 - 2, length):
                # odd courses only, so a wall reads as a wall and not as noise
                if (x // 4 * 7 + y // course * 5) % 5 < 2:
                    d.line((x, y, min(x + length - 3, x1 - 1), y), fill=px(joint))
                if (x * 5 + y * 3) % 11 == 0:
                    d.line((x, y - 2, min(x + 3, x1 - 1), y - 2), fill=px(light))
    d.rectangle((x0, y0, x1, y1), outline=px("ink"))


def roof(d, x0, y0, x1, y1, kind):
    """A roof sloping towards you: the ridge in from the eaves at both ends."""
    face, joint, light = ROOFS[kind]
    slope = 5
    d.polygon([(x0 + slope, y0), (x1 - slope, y0), (x1, y1), (x0, y1)], fill=px(face), outline=px("ink"))
    for i, y in enumerate(range(y0 + 5, y1 - 1, 5)):
        inset = slope - slope * (y - y0) // (y1 - y0)
        d.line((x0 + inset + 1, y, x1 - inset - 1, y), fill=px(joint))
        for x in range(x0 + inset + 4 + (i % 2) * 4, x1 - inset - 2, 8):
            d.line((x, y, x, min(y + 4, y1 - 1)), fill=px(joint))
    d.line((x0 + slope + 1, y0 + 1, x1 - slope - 1, y0 + 1), fill=px(light))
    d.line((x0 + 1, y1 - 1, x1 - 1, y1 - 1), fill=px(joint))


def gable(d, cx, top, half, bottom, wall_kind, roof_kind):
    """A gable facing you: a triangle of wall under two edges of roof."""
    face, joint, light = ROOFS[roof_kind]
    d.polygon([(cx, top), (cx + half, bottom), (cx - half, bottom)], fill=px(WALLS[wall_kind][0]))
    for k in range(4):
        d.line((cx, top + k, cx - half, bottom + k), fill=px("ink" if k in (0, 3) else light if k == 1 else face))
        d.line((cx, top + k, cx + half, bottom + k), fill=px("ink" if k in (0, 3) else light if k == 1 else face))


def chimney(d, x, y, h=12):
    box(d, x, y, x + 7, y + h, "brick", light="flame")
    box(d, x - 1, y, x + 8, y + 2, "wine")
    d.rectangle((x + 2, y - 3, x + 5, y - 1), fill=px("timber"), outline=px("ink"))


def door(d, cx, b, fill, light, lamp=None):
    """The one door every building has. Its step is on the bottom row, where its path begins."""
    x0, y0 = cx - DOOR_W // 2, b - DOOR_H - 2
    box(d, x0 - 2, y0 - 2, x0 + DOOR_W + 1, b - 1, "bone", light="bone")
    box(d, x0, y0, x0 + DOOR_W - 1, b - 2, fill, light=light)
    for px0 in (x0 + 3, x0 + 9):
        d.rectangle((px0, y0 + 5, px0 + 3, y0 + 13), outline=px("ink"))
        d.rectangle((px0, y0 + 17, px0 + 3, y0 + 25), outline=px("ink"))
    d.point((x0 + DOOR_W - 3, y0 + 15), fill=px("gold"))
    d.rectangle((x0 - 3, b - 2, x0 + DOOR_W + 2, b - 1), fill=px("ash"), outline=px("ink"))
    if lamp:
        box(d, cx - 3, y0 - 11, cx + 2, y0 - 4, lamp, light="bone")


def window(d, cx, top, lit=False, w=12, h=16, bars=False):
    x0 = cx - w // 2
    box(d, x0 - 1, top - 1, x0 + w, top + h, "bone")
    d.rectangle((x0, top, x0 + w - 1, top + h - 1), fill=px("gold" if lit else "night"), outline=px("ink"))
    if lit:
        d.rectangle((x0 + 1, top + h - 5, x0 + w - 2, top + h - 2), fill=px("amber"))
    else:
        d.line((x0 + 2, top + 2, x0 + 3, top + 2), fill=px("dusk"))
    d.line((x0 + w // 2, top, x0 + w // 2, top + h - 1), fill=px("ink"))
    d.line((x0, top + h // 2, x0 + w - 1, top + h // 2), fill=px("ink"))
    if bars:
        for x in (x0 + 3, x0 + 9):
            d.line((x, top, x, top + h - 1), fill=px("slate"))
    d.rectangle((x0 - 2, top + h + 1, x0 + w + 1, top + h + 2), fill=px("ash"), outline=px("ink"))


def beams(d, x0, y0, x1, y1, posts):
    """Timbers over a rendered wall."""
    for y in (y0, y1 - 2):
        d.rectangle((x0, y, x1, y + 2), fill=px("oak"))
    for x in posts:
        d.rectangle((x - 1, y0, x + 1, y1), fill=px("oak"))


def shell(w, storeys, wall_kind, roof_kind, chimneys=()):
    """A building's walls and roof on a canvas a multiple of 16 wide and high. Returns the picture and where things go:
    its middle, the bottom, and the top of each floor from the ground up."""
    body = STOREY + UPPER * (storeys - 1)
    high = body + ROOF + 12
    W, H = -(-(w + 2 * MARGIN + 2) // 16) * 16, -(-high // 16) * 16
    im, d = canvas(W, H)
    x0 = (W - w) // 2
    x1, b = x0 + w - 1, H
    for cx in chimneys:
        chimney(d, x0 + cx, b - body - ROOF - 6)
    wall(d, x0, b - body, x1, b - 1, wall_kind)
    roof(d, x0 - MARGIN, b - body - ROOF, x1 + MARGIN, b - body + 1, roof_kind)
    floors = [b - STOREY - UPPER * k for k in range(storeys)]
    return im, d, x0, x1, W // 2, b, floors


def sign(d, cx, y, w, fill, edge="ink"):
    """A painted board with a line of lettering too small to read."""
    box(d, cx - w // 2, y, cx + w // 2, y + 7, fill, edge)
    for k, x in enumerate(range(cx - w // 2 + 4, cx + w // 2 - 4, 4)):
        d.line((x, y + 3, x + (2 if k % 3 else 1), y + 3), fill=px("gold"))
        d.point((x, y + 4), fill=px("gold"))


def post_office():
    im, d, x0, x1, cx, b, (g, u) = shell(76, 2, "brick", "slate", [10])
    window(d, x0 + 19, u + 6), window(d, cx, u + 6), window(d, x1 - 19, u + 6)
    sign(d, x0 + 52, g, 42, "moss")
    door(d, x0 + 16, b, "leaf", "grass")
    # the shop window, lit, with parcels in it
    box(d, x0 + 32, b - 24, x1 - 5, b - 7, "gold")
    d.rectangle((x0 + 33, b - 12, x1 - 6, b - 8), fill=px("amber"))
    for x, h, c in ((36, 5, "timber"), (44, 7, "straw"), (53, 4, "timber"), (60, 6, "straw")):
        box(d, x0 + x, b - 8 - h, x0 + x + 5, b - 8, c)
    d.line((x0 + 51, b - 24, x0 + 51, b - 7), fill=px("ink"))
    d.rectangle((x0 + 30, b - 6, x1 - 3, b - 4), fill=px("ash"), outline=px("ink"))
    return im


def inn():
    im, d, x0, x1, cx, b, (g, u) = shell(108, 2, "render", "tile", [8, 92])
    beams(d, x0 + 1, u + 1, x1 - 1, g, [x0 + 2, x0 + 28, cx - 16, cx + 15, x1 - 28, x1 - 2])
    gable(d, cx, u - 21, 21, u + 1, "render", "tile")
    window(d, cx, u - 9, True, 8, 8)
    for x in (x0 + 15, x1 - 15):
        window(d, x, u + 6)
    window(d, cx, u + 6, True)
    for x in (x0 + 14, x0 + 34, x1 - 34, x1 - 14):
        window(d, x, g + 11, True)
    door(d, cx, b, "timber", "straw", lamp="gold")
    return im


def police_station():
    im, d, x0, x1, cx, b, (g,) = shell(92, 1, "stone", "slate", [74])
    for x in (x0 + 16, x1 - 16):
        window(d, x, g + 11, True, bars=True)
    door(d, cx, b, "dusk", "sky")
    box(d, cx - 4, g - 9, cx + 3, g + 1, "sky", light="mist")  # the blue lamp, over the door
    d.rectangle((cx - 2, g - 6, cx + 1, g - 2), fill=px("ice"))
    return im


def surgery():
    im, d, x0, x1, cx, b, (g, u) = shell(92, 2, "render", "slate", [6, 78])
    # the sickroom's window in the roof, lit
    d.rectangle((cx - 9, u - 14, cx + 8, u + 1), fill=px("bone"), outline=px("ink"))
    window(d, cx, u - 11, True, 10, 10)
    gable(d, cx, u - 23, 13, u - 13, "render", "slate")
    for x in (x0 + 14, x0 + 32, x1 - 32, x1 - 14):
        window(d, x, u + 6)
    for x in (x0 + 14, x1 - 14):
        window(d, x, g + 11)
    door(d, cx, b, "shadow", "slate")
    box(d, cx + 13, b - 20, cx + 19, b - 15, "gold")  # the brass plate
    return im


def row_house():
    """The clockmaker's: his sign over the window."""
    im, d, x0, x1, cx, b, (g, u) = shell(56, 2, "sandstone", "slate", [6])
    window(d, x0 + 15, u + 6), window(d, x1 - 15, u + 6)
    door(d, x0 + 15, b, "timber", "straw")
    window(d, x1 - 14, g + 13)
    sign(d, x1 - 14, g + 1, 24, "shadow")
    return im


def row_house_b():
    im, d, x0, x1, cx, b, (g, u) = shell(56, 2, "render", "tile", [42])
    window(d, x0 + 15, u + 6), window(d, x1 - 15, u + 6)
    door(d, x1 - 15, b, "sky", "ice")
    window(d, x0 + 14, g + 11)
    return im


def cottage():
    im, d, x0, x1, cx, b, (g,) = shell(56, 1, "stone", "slate", [8])
    door(d, x0 + 17, b, "moss", "leaf")
    window(d, x1 - 14, g + 11, True)
    return im


WHEEL = (20, 52)  # the mill wheel, seen from its edge


def wheel(k):
    """The wheel edge on, its paddles coming round towards you."""
    w, h = WHEEL
    im, d = canvas(w, h)
    box(d, 1, 0, w - 2, h - 1, "bark")
    for y in range(k * 2 - 10, h, 10):
        if y > 0:
            d.line((4, y, w - 5, y), fill=px("ink"))
        for j, c in ((1, "straw"), (2, "timber"), (3, "timber"), (4, "oak")):
            if 0 < y + j < h - 1:
                d.line((4, y + j, w - 5, y + j), fill=px(c))
    for x in (2, w - 4):
        d.rectangle((x, 1, x + 1, h - 2), fill=px("oak"))
    d.line((2, 1, 2, h - 2), fill=px("timber"))
    return im


MILL_WHEEL = (92, 71)  # where the wheel's top-left goes on the mill's picture


def mill():
    """The mill on the bank: its wheel hangs in the race on the right."""
    im, d, x0, x1, cx, b, (g, u) = shell(84, 2, "stone", "slate", [8])
    out, d = canvas(112, im.height + 11)
    out.alpha_composite(im, (0, 0))
    for x in (x0 + 14, x0 + 42, x1 - 14):
        window(d, x, u + 6)
    door(d, x0 + 22, b, "timber", "straw")
    window(d, x1 - 22, g + 10, True, 16, 16)  # the office
    box(d, x1 - 2, b - 18, x1 + 14, b - 14, "oak", light="timber")  # the axle
    out.alpha_composite(wheel(0), MILL_WHEEL)
    return out


FACE_R = 8
FACE = (24, 58)  # the middle of the clock's face


def clock_tower():
    im, d = canvas(48, 128)
    x0, x1, b = 7, 40, 128
    wall(d, x0, 42, x1, b - 1, "sandstone")
    # the belfry: open, with the bell in it
    box(d, x0 + 2, 20, x1 - 2, 42, "shadow")
    for x in (x0 + 2, x1 - 6):
        box(d, x, 20, x + 4, 42, "straw", light="sand")
    d.polygon([(24, 24), (27, 27), (28, 34), (31, 37), (16, 37), (19, 34), (20, 27), (23, 24)], fill=px("amber"), outline=px("ink"))
    d.line((21, 28, 20, 35), fill=px("gold"))
    d.point((23, 38), fill=px("gold")), d.point((24, 38), fill=px("gold"))
    d.polygon([(23, 1), (24, 1), (45, 20), (2, 20)], fill=px("slate"), outline=px("ink"))
    for y in (7, 12, 17):
        half = (y - 1) * 21 // 19
        d.line((24 - half + 1, y, 23 + half, y), fill=px("shadow"))
    box(d, x0 - 3, 41, x1 + 3, 45, "sand", light="bone")
    box(d, x0 - 2, 71, x1 + 2, 74, "sand", light="bone")
    window(d, 24, 78, False, 8, 10)
    door(d, 24, b, "timber", "straw")
    x, y = FACE
    d.ellipse((x - FACE_R - 1, y - FACE_R - 1, x + FACE_R + 1, y + FACE_R + 1), fill=px("bone"), outline=px("ink"))
    return im


ALL = {"town/post_office.png": post_office, "town/inn.png": inn, "town/police_station.png": police_station, "town/surgery.png": surgery,
       "town/row_house.png": row_house, "town/row_house_b.png": row_house_b, "town/cottage.png": cottage, "town/mill.png": mill,
       "town/clock_tower.png": clock_tower}


def main():
    for path, draw in ALL.items():
        save(draw(), path)
    for k in range(5):
        save(wheel(k), f"town/wheel_{k}.png")
    sheet = Image.new("RGBA", (wheel(0).width * 5, wheel(0).height))
    for k in range(5):
        sheet.alpha_composite(wheel(k), (k * wheel(0).width, 0))
    save(sheet, "town/wheel.png")
