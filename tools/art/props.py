"""Things in the street and in the rooms, drawn from the front like the buildings: what is flat, straight or repeated, and whatever
has to match its neighbours. People stand 26 px tall beside them."""
from draw import box, canvas, px, save


# ------------------------------------------------------------------------------------------------ the street

def bus():
    """The last bus, side on, facing left: it stands along the street, by the stop."""
    im, d = canvas(112, 48)
    box(d, 3, 5, 107, 38, "leaf")
    d.rectangle((4, 6, 106, 22), fill=px("sand"))
    d.rectangle((6, 3, 104, 6), fill=px("bone"), outline=px("ink"))  # the roof
    d.line((4, 23, 106, 23), fill=px("ink"))
    d.line((4, 24, 106, 24), fill=px("grass"))
    d.rectangle((4, 34, 106, 37), fill=px("moss"))
    for x in range(20, 86, 13):  # passengers' windows, lit
        box(d, x, 9, x + 10, 20, "gold")
        d.rectangle((x + 1, 17, x + 9, 19), fill=px("amber"))
    box(d, 5, 9, 15, 20, "dusk")  # the driver's
    d.line((7, 11, 9, 11), fill=px("ice"))
    box(d, 89, 9, 101, 36, "moss")  # the door, at the back
    box(d, 91, 11, 99, 21, "gold")
    d.rectangle((0, 24, 4, 36), fill=px("moss"), outline=px("ink"))  # the bonnet
    box(d, 0, 27, 3, 31, "gold")
    box(d, 1, 37, 109, 40, "slate")
    for cx in (20, 80):
        d.pieslice((cx - 10, 28, cx + 10, 48), 180, 360, fill=px("ink"))
        d.ellipse((cx - 8, 31, cx + 8, 47), fill=px("shadow"), outline=px("ink"))
        d.ellipse((cx - 4, 35, cx + 4, 43), fill=px("ash"), outline=px("ink"))
    return im


def bus_stop():
    im, d = canvas(16, 48)
    box(d, 7, 12, 9, 47, "stone")
    box(d, 2, 2, 14, 13, "bone")
    d.rectangle((4, 4, 12, 7), fill=px("moss"))
    d.line((4, 10, 12, 10), fill=px("slate"))
    return im


def bench():
    im, d = canvas(32, 24)
    for x in (4, 25):
        box(d, x, 4, x + 2, 23, "slate")
    for y in (3, 8):
        box(d, 1, y, 30, y + 3, "timber", light="straw")
    box(d, 1, 14, 30, 18, "straw", light="sand")
    return im


def pump():
    """The town's pump, over its trough."""
    im, d = canvas(32, 40)
    box(d, 12, 6, 20, 37, "moss")
    d.line((14, 8, 14, 30), fill=px("leaf"))
    d.rectangle((11, 3, 21, 7), fill=px("leaf"), outline=px("ink"))
    d.rectangle((14, 0, 18, 3), fill=px("moss"), outline=px("ink"))
    d.line((21, 9, 27, 13, 27, 22), fill=px("ink"), width=3)  # the handle
    d.line((21, 9, 27, 13, 27, 22), fill=px("stone"))
    box(d, 5, 14, 12, 17, "leaf")  # the spout
    d.line((6, 18, 6, 27), fill=px("ice"))
    box(d, 1, 26, 30, 39, "stone", light="ash")
    d.rectangle((3, 28, 28, 30), fill=px("sky"), outline=px("ink"))
    return im


def signpost():
    im, d = canvas(48, 48)
    box(d, 22, 0, 25, 47, "bone")
    d.rectangle((21, 0, 26, 2), fill=px("ash"), outline=px("ink"))
    for y, tip, tail in ((5, 45, 20), (15, 2, 27)):  # the mill to the right, Church Lane to the left
        k = 1 if tip > tail else -1
        d.polygon([(tail, y), (tip - 4 * k, y), (tip, y + 4), (tip - 4 * k, y + 8), (tail, y + 8)], fill=px("bone"), outline=px("ink"))
        for x in range(min(tail, tip - 5 * k) + 3, max(tail, tip - 5 * k) - 2, 4):
            d.line((x, y + 4, x + 2, y + 4), fill=px("slate"))
    box(d, 15, 26, 32, 33, "bone")  # the dam, straight on
    d.line((18, 30, 29, 30), fill=px("slate"))
    return im


def handcart():
    """The mill's cart, its sacks tied down under a wet sheet."""
    im, d = canvas(64, 40)
    d.polygon([(8, 19), (13, 8), (20, 4), (28, 7), (36, 3), (44, 8), (48, 19)], fill=px("slate"), outline=px("ink"))
    d.line((14, 9, 20, 6), fill=px("stone")), d.line((30, 8, 36, 5), fill=px("stone"))
    for x in (19, 37):
        d.line((x, 5, x + 2, 19), fill=px("sand"))
    box(d, 5, 18, 51, 28, "timber", light="straw")
    d.rectangle((9, 21, 47, 25), fill=px("oak"))
    for x in range(12, 45, 5):
        d.line((x, 23, x + 3, 23), fill=px("sand"))
    d.line((51, 21, 62, 18), fill=px("ink"), width=3)  # the handles
    d.line((51, 21, 61, 18), fill=px("timber"))
    box(d, 47, 28, 49, 39, "oak")
    d.ellipse((15, 20, 34, 39), fill=(0, 0, 0, 0), outline=px("ink"))
    d.ellipse((16, 21, 33, 38), outline=px("oak"), width=2)
    d.ellipse((18, 23, 31, 36), outline=px("ink"))
    for a, b in (((24, 23), (24, 36)), ((18, 29), (31, 29)), ((20, 25), (29, 34)), ((29, 25), (20, 34))):
        d.line((*a, *b), fill=px("oak"))
    d.rectangle((23, 28, 26, 31), fill=px("ash"), outline=px("ink"))
    return im


def water_butt():
    """A barrel left open to the rain, full to the brim."""
    im, d = canvas(32, 32)
    d.polygon([(5, 6), (26, 6), (28, 18), (26, 31), (5, 31), (3, 18)], fill=px("timber"), outline=px("ink"))
    for x in (9, 14, 18, 23):
        d.line((x, 9, x, 30), fill=px("oak"))
    for y in (13, 25):
        d.rectangle((4, y, 27, y + 2), fill=px("slate"), outline=px("ink"))
    d.ellipse((4, 2, 27, 10), fill=px("sky"), outline=px("ink"))
    d.line((9, 5, 14, 5), fill=px("mist")), d.line((17, 7, 21, 7), fill=px("ice"))
    return im


def ladder():
    """The lamplighter's."""
    im, d = canvas(16, 48)
    for x in (3, 11):
        box(d, x, 0, x + 2, 47, "straw")
    for y in range(5, 46, 7):
        box(d, 4, y, 12, y + 2, "sand")
    return im


def rowboat():
    """Seen from above, lying along the bank, with rain in it."""
    im, d = canvas(64, 32)
    d.polygon([(2, 16), (12, 6), (30, 3), (54, 5), (60, 10), (60, 22), (54, 27), (30, 29), (12, 26)], fill=px("timber"), outline=px("ink"))
    d.polygon([(8, 16), (15, 10), (31, 7), (52, 9), (56, 12), (56, 20), (52, 23), (31, 25), (15, 22)], fill=px("dusk"), outline=px("ink"))
    for x in (20, 34, 48):
        box(d, x, 8, x + 4, 24, "straw", light="sand")
    d.line((26, 13, 31, 13), fill=px("ice")), d.line((41, 19, 45, 19), fill=px("ice"))
    return im


def sacks():
    im, d = canvas(48, 32)
    d.rectangle((6, 10, 42, 30), fill=px("timber"))
    for x, y in ((1, 14), (16, 14), (31, 14), (8, 2), (24, 2)):
        d.polygon([(x + 4, y + 2), (x + 11, y + 2), (x + 15, y + 9), (x + 14, y + 17), (x + 1, y + 17), (x, y + 9)], fill=px("sand"), outline=px("ink"))
        d.rectangle((x + 5, y, x + 10, y + 3), fill=px("straw"), outline=px("ink"))
        d.line((x + 3, y + 14, x + 12, y + 14), fill=px("straw"))
    return im


def plot():
    """Two rows of somebody's cabbages."""
    im, d = canvas(48, 16)
    box(d, 0, 1, 47, 15, "oak", edge="bark")
    for y in (3, 9):
        for x in range(3, 44, 8):
            d.ellipse((x, y, x + 5, y + 5), fill=px("leaf"), outline=px("pine"))
            d.point((x + 2, y + 2), fill=px("grass"))
    return im


def hedge(left, right, up, down):
    """A clipped hedge, one cell of it, joined to its neighbours on the sides given."""
    im, d = canvas(16, 16)
    x0, x1 = 0 if left else 2, 15 if right else 13
    y0, y1 = 0 if up else 1, 15
    d.rectangle((x0, y0, x1, y1), fill=px("moss"))
    for x, y in ((3, 3), (8, 2), (12, 5), (5, 8), (10, 9), (3, 12), (13, 12), (8, 13)):
        d.line((x, y, x + 1, y), fill=px("leaf"))
        d.point((x + 2, y + 1), fill=px("pine"))
    if not up:
        d.line((x0, y0, x1, y0), fill=px("leaf"))
    if not down:
        d.rectangle((x0, 13, x1, 15), fill=px("pine"))
    for on, line in ((left, (x0, y0, x0, y1)), (right, (x1, y0, x1, y1)), (up, (x0, y0, x1, y0)), (down, (x0, y1, x1, y1))):
        if not on:
            d.line(line, fill=px("ink"))
    return im


def hedges():
    """The sixteen ways a cell of hedge joins, in the order scene.py reads them: 1 up, 2 right, 4 down, 8 left."""
    sheet, _ = canvas(64, 64)
    for i in range(16):
        sheet.alpha_composite(hedge(i & 8, i & 2, i & 1, i & 4), (i % 4 * 16, i // 4 * 16))
    return sheet


# ------------------------------------------------------------------------------------------------ rooms

def desk(w, top, fill="oak", light="timber", h=48):
    """A desk from the front: a top seen a little from above, a panel and two stacks of drawers."""
    im, d = canvas(w, h)
    b = h - 1
    box(d, 3, top + 9, w - 4, b, fill)
    for x0, x1 in ((5, w // 3), (w - 1 - w // 3, w - 6)):
        for y in (top + 11, top + 17):
            if y + 5 < b:
                box(d, x0, y, x1, y + 5, light)
                d.line(((x0 + x1) // 2 - 1, y + 3, (x0 + x1) // 2 + 1, y + 3), fill=px("gold"))
    d.rectangle((w // 3 + 2, top + 12, w - 3 - w // 3, b), fill=px("shadow"), outline=px("ink"))
    box(d, 1, top, w - 2, top + 9, light, light="straw")
    return im, d


def paper(d, x, y, w=8, h=5):
    box(d, x, y, x + w, y + h, "bone")
    for k in range(2, h, 2):
        d.line((x + 2, y + k, x + w - 2, y + k), fill=px("stone"))


def desk_lamp(d, x, y):
    d.rectangle((x + 3, y + 5, x + 4, y + 11), fill=px("gold"))
    box(d, x + 1, y + 11, x + 6, y + 13, "straw")
    d.polygon([(x + 2, y), (x + 5, y), (x + 8, y + 5), (x - 1, y + 5)], fill=px("leaf"), outline=px("ink"))
    d.line((x + 1, y + 6, x + 6, y + 6), fill=px("gold"))


def doctor_desk():
    im, d = desk(64, 16)
    desk_lamp(d, 6, 5)
    paper(d, 19, 17), paper(d, 25, 19)
    paper(d, 42, 17)
    box(d, 54, 13, 57, 20, "dusk")
    return im


def office_desk():
    im, d = desk(64, 16, "bark", "oak")
    desk_lamp(d, 52, 5)
    for x, y in ((6, 13), (7, 11), (6, 9)):
        paper(d, x, y, 10, 5)
    for x, n in ((24, 3), (31, 5), (38, 2)):  # coins, in piles
        for k in range(n):
            d.rectangle((x, 21 - 2 * k, x + 4, 22 - 2 * k), fill=px("gold"), outline=px("straw"))
    return im


def police_desk():
    im, d = desk(64, 16, "wine", "brick")
    d.polygon([(22, 17), (32, 19), (42, 17), (42, 23), (32, 25), (22, 23)], fill=px("bone"), outline=px("ink"))
    d.line((32, 19, 32, 24), fill=px("ash"))
    for y in (20, 22):
        d.line((25, y, 29, y), fill=px("slate")), d.line((35, y, 39, y), fill=px("slate"))
    box(d, 9, 19, 15, 23, "ink")  # the telephone
    box(d, 11, 9, 13, 19, "shadow")
    d.ellipse((9, 6, 15, 11), fill=px("shadow"), outline=px("ink"))
    desk_lamp(d, 51, 5)
    return im


def telegraph():
    im, d = desk(48, 16)
    d.ellipse((24, 2, 41, 24), fill=px("sky"), outline=px("ink"))  # the instrument under its glass
    d.rectangle((24, 13, 41, 24), fill=px("sky"))
    d.line((24, 12, 24, 22), fill=px("ink")), d.line((41, 12, 41, 22), fill=px("ink"))
    d.line((27, 6, 27, 12), fill=px("mist"))
    d.ellipse((29, 9, 36, 16), fill=px("gold"), outline=px("ink"))
    box(d, 27, 17, 38, 20, "straw")
    box(d, 22, 21, 43, 24, "bark")
    d.line((21, 18, 14, 18, 14, 22, 8, 22), fill=px("bone"), width=2)  # the tape
    box(d, 5, 17, 11, 20, "straw")
    return im


def table():
    im, d = canvas(48, 32)
    for x in (5, 39):
        box(d, x, 14, x + 3, 31, "oak")
    box(d, 1, 6, 46, 15, "straw", light="sand")
    box(d, 8, 3, 15, 11, "bone")  # a mug and a plate
    d.ellipse((26, 6, 38, 12), fill=px("bone"), outline=px("ink"))
    return im


def inn_table():
    im, d = canvas(48, 32)
    for x in (2, 36):
        box(d, x, 20, x + 9, 23, "timber", light="straw")
        for dx in (1, 7):
            d.line((x + dx, 24, x + dx, 31), fill=px("ink"))
    box(d, 21, 16, 26, 31, "oak")
    box(d, 7, 8, 40, 17, "timber", light="straw")
    for x in (13, 29):
        box(d, x, 3, x + 5, 12, "amber")
        d.rectangle((x, 2, x + 5, 5), fill=px("bone"), outline=px("ink"))
        d.rectangle((x + 6, 6, x + 7, 9), fill=px("amber"), outline=px("ink"))
    return im


def bed():
    """Made up, its foot towards you."""
    im, d = canvas(32, 48)
    box(d, 2, 2, 29, 20, "timber", light="straw")
    box(d, 6, 10, 25, 20, "bone")
    box(d, 3, 19, 28, 42, "brick", light="flame")
    d.rectangle((4, 21, 27, 24), fill=px("bone"))
    for y in (30, 36):
        d.line((4, y, 27, y), fill=px("wine"))
    box(d, 2, 38, 29, 47, "timber", light="straw")
    return im


def kegs():
    """Three barrels on a rack, their taps towards you."""
    im, d = canvas(48, 48)
    for cx, cy in ((12, 33), (35, 33), (24, 13)):
        d.ellipse((cx - 11, cy - 11, cx + 11, cy + 11), fill=px("timber"), outline=px("ink"))
        d.ellipse((cx - 9, cy - 9, cx + 9, cy + 9), outline=px("slate"))
        for x in (cx - 4, cx + 1, cx + 5):
            d.line((x, cy - 6, x, cy + 6), fill=px("oak"))
        box(d, cx - 1, cy + 3, cx + 1, cy + 8, "gold")
    box(d, 0, 43, 47, 47, "oak", light="timber")
    return im


def cabinet():
    """The doctor's bottles, behind glass."""
    im, d = canvas(32, 48)
    box(d, 1, 2, 30, 47, "bone")
    for y, row in ((6, "leaf dusk brick leaf amber"), (18, "amber leaf leaf dusk brick"), (30, "dusk brick amber leaf leaf")):
        box(d, 4, y, 27, y + 10, "shadow")
        for k, c in enumerate(row.split()):
            x = 6 + k * 4
            d.rectangle((x, y + 4, x + 2, y + 9), fill=px(c))
            d.point((x + 1, y + 3), fill=px("ash"))
            d.line((x, y + 7, x + 2, y + 7), fill=px("bone"))
    d.line((16, 6, 16, 40), fill=px("ink"))
    return im


def stove():
    """The keeper's range: its fire, a kettle, the pipe, and a photograph over it."""
    im, d = canvas(48, 64)
    box(d, 35, 0, 40, 40, "slate", light="stone")
    box(d, 4, 38, 43, 63, "shadow", light="slate")
    box(d, 2, 35, 45, 39, "slate", light="stone")
    box(d, 8, 44, 21, 56, "ink")
    d.polygon([(10, 55), (12, 48), (14, 52), (16, 46), (18, 51), (19, 55)], fill=px("amber"))
    d.line((13, 54, 17, 54), fill=px("gold"))
    for y in (47, 51):
        d.line((8, y, 21, y), fill=px("slate"))
    box(d, 26, 44, 39, 56, "slate", light="stone")
    d.line((29, 48, 36, 48), fill=px("gold"))
    d.ellipse((10, 25, 23, 36), fill=px("stone"), outline=px("ink"))  # the kettle
    d.line((23, 30, 27, 27), fill=px("ink"), width=2)
    d.arc((12, 20, 21, 30), 180, 360, fill=px("ink"))
    box(d, 8, 2, 25, 15, "bone", edge="oak")  # somebody holding up a fish
    d.rectangle((15, 7, 17, 13), fill=px("slate")), d.point((16, 5), fill=px("ink"))
    d.line((11, 8, 14, 8), fill=px("stone")), d.line((18, 8, 21, 8), fill=px("stone"))
    return im


def shelves(w, h, rows, things):
    """Shelves with their back to the wall; things(d, x0, x1, y) stands what they hold on a shelf at height y."""
    im, d = canvas(w, h)
    box(d, 1, 0, w - 2, h - 1, "timber", light="straw")
    step = (h - 6) // rows
    for k in range(rows):
        y = 4 + k * step
        d.rectangle((4, y, w - 5, y + step - 4), fill=px("bark"), outline=px("ink"))
        things(d, 6, w - 7, y + step - 5)
    return im


def bookshelf():
    colours = ("brick", "dusk", "moss", "straw", "wine", "leaf", "brick", "sky")

    def books(d, x0, x1, y):
        for k, x in enumerate(range(x0, x1 - 1, 3)):
            tall = 7 + (x * 5 + y) % 3
            d.rectangle((x, y - tall, x + 1, y), fill=px(colours[(k + y) % len(colours)]))
    return shelves(32, 48, 3, books)


def dresser():
    def plates(d, x0, x1, y):
        for x in (x0 + 1, x0 + 10):
            d.ellipse((x, y - 8, x + 8, y), fill=px("ice"), outline=px("dusk"))
    return shelves(32, 48, 3, plates)


def bar():
    """The inn's bar from the front, with its stools and what has been poured."""
    im, d = canvas(64, 32)
    box(d, 3, 9, 60, 27, "oak")
    for x in range(6, 56, 9):
        d.rectangle((x, 12, x + 6, 25), fill=px("timber"), outline=px("bark"))
    box(d, 1, 5, 62, 10, "straw", light="sand")
    for x in (8, 15, 22):
        box(d, x, 0, x + 4, 7, "amber")
        d.line((x + 1, 1, x + 3, 1), fill=px("bone"))
    box(d, 52, 0, 55, 7, "moss")
    for x in (10, 27, 44):
        box(d, x, 18, x + 10, 21, "brick", light="flame")
        for dx in (1, 8):
            d.line((x + dx, 22, x + dx, 31), fill=px("ink"), width=2)
    return im


def armchair():
    im, d = canvas(32, 40)
    d.rounded_rectangle((5, 1, 26, 28), 5, fill=px("leaf"), outline=px("ink"))
    d.line((9, 4, 22, 4), fill=px("grass"))
    for x, y in ((11, 9), (20, 9), (15, 14)):
        d.point((x, y), fill=px("moss"))
    box(d, 7, 21, 24, 30, "grass", edge="ink")
    for x in (1, 23):
        d.rounded_rectangle((x, 15, x + 7, 35), 3, fill=px("leaf"), outline=px("ink"))
        d.line((x + 2, 17, x + 5, 17), fill=px("grass"))
    box(d, 7, 29, 24, 35, "moss")
    for x in (3, 25):
        box(d, x, 35, x + 3, 39, "oak")
    return im


def coat_stand():
    """A wet overcoat on a stand, dripping."""
    im, d = canvas(32, 48)
    box(d, 14, 0, 17, 46, "timber")
    box(d, 6, 43, 25, 47, "oak", light="timber")
    d.polygon([(14, 5), (17, 5), (25, 10), (27, 27), (23, 28), (22, 38), (9, 38), (8, 28), (4, 27), (6, 10)], fill=px("shadow"), outline=px("ink"))
    d.line((15, 8, 15, 36), fill=px("ink"))
    d.line((9, 13, 9, 25), fill=px("slate")), d.line((21, 13, 21, 33), fill=px("slate"))
    for y in (15, 21, 27):
        d.point((17, y), fill=px("ash"))
    for x, y in ((8, 31), (12, 41), (19, 40), (24, 31)):
        d.line((x, y, x, y + 2), fill=px("ice"))
    return im


def stepladder():
    im, d = canvas(32, 48)
    for x in (4, 24):
        box(d, x, 6, x + 3, 47, "straw")
    for y in (14, 22, 30, 38):
        box(d, 5, y, 26, y + 3, "timber", light="sand")
    box(d, 3, 3, 28, 8, "sand")
    return im


def stairs_up():
    """A flight going up through the back wall."""
    im, d = canvas(32, 48)
    box(d, 1, 0, 30, 47, "shadow")
    for k, y in enumerate(range(4, 46, 6)):
        box(d, 5, y, 26, y + 6, "timber", light="straw")
        d.rectangle((9, y + 1, 22, y + 5), fill=px("brick"))
        d.line((9, y + 1, 22, y + 1), fill=px("flame"))
    for x in (2, 27):
        box(d, x, 2, x + 2, 47, "oak", light="timber")
    return im


def wall_clock():
    im, d = canvas(16, 32)
    box(d, 3, 1, 12, 30, "oak", light="timber")
    d.ellipse((2, 2, 13, 13), fill=px("bone"), outline=px("ink"))
    d.line((8, 8, 8, 5), fill=px("ink")), d.line((8, 8, 7, 6), fill=px("slate"))
    box(d, 5, 16, 10, 27, "shadow")
    d.line((8, 17, 8, 23), fill=px("straw"))
    d.rectangle((7, 22, 9, 24), fill=px("gold"))
    return im


# ------------------------------------------------------------------------------------------------ the dam and the mill

def race_gate(down):
    """The gate over the race: tied up out of the water, or dropped into it."""
    im, d = canvas(64, 48)
    y = 24 if down else 9
    box(d, 9, y, 54, y + 21, "timber", light="straw")
    for k in (7, 14):
        d.line((10, y + k, 53, y + k), fill=px("bark"))
    for x in (2, 56):
        box(d, x, 2, x + 5, 47, "oak", light="straw")
    box(d, 1, 0, 62, 5, "timber", light="straw")
    d.line((31, 5, 31, 10 if down else y), fill=px("sand"), width=2)
    return im


def winch_handle():
    """The iron handle, on the wheel's axle."""
    im, d = canvas(32, 32)
    d.line((15, 15, 26, 24), fill=px("ink"), width=5)
    d.line((15, 15, 26, 24), fill=px("ash"), width=2)
    box(d, 24, 20, 29, 30, "timber", light="straw")
    d.rectangle((13, 13, 18, 18), fill=px("ash"), outline=px("ink"))
    return im


ALL = {"town/bus.png": bus, "town/bus_stop.png": bus_stop, "town/bench.png": bench, "town/pump.png": pump, "town/signpost.png": signpost,
       "town/handcart.png": handcart, "town/water_butt.png": water_butt, "town/ladder.png": ladder, "town/rowboat.png": rowboat,
       "town/sacks.png": sacks, "town/plot.png": plot, "hedge.png": hedges, "rooms/doctor_desk.png": doctor_desk, "rooms/office_desk.png": office_desk,
       "rooms/police_desk.png": police_desk, "rooms/telegraph.png": telegraph, "rooms/table.png": table, "rooms/inn_table.png": inn_table,
       "rooms/bed.png": bed, "rooms/bookshelf.png": bookshelf, "rooms/dresser.png": dresser, "rooms/bar.png": bar,
       "rooms/armchair.png": armchair, "rooms/coat_wet.png": coat_stand, "rooms/kegs.png": kegs, "rooms/medicine_cabinet.png": cabinet, "rooms/stove.png": stove,
       "rooms/stepladder.png": stepladder, "rooms/stairs_up.png": stairs_up, "rooms/wall_clock.png": wall_clock,
       "town/race_gate.png": lambda: race_gate(False), "town/race_gate_down.png": lambda: race_gate(True), "town/winch_handle.png": winch_handle}


def main():
    for path, draw in ALL.items():
        save(draw(), path)
