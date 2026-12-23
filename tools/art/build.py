"""Builds the game's textures: the raw pictures in art/pixellab snapped to the palette, the ones in art/shared as they are, and
the ones drawn here in code. Run as part of make.py. A new raw picture comes from batch.py or characters.py."""
import json, math, os, shutil
import buildings, props
from PIL import Image, ImageDraw
from palette import NAMED
from qc import OPEN, holes
from recolour import recolour
from common import ROOT, T, TEX as OUT
from draw import box, canvas, px, save

ART = os.path.join(ROOT, "art")
GREENS = {NAMED[n] for n in ("pine", "moss", "leaf", "grass", "spring")}


def swap(im, pairs):
    """Swap palette colours, e.g. one step lighter along a ramp."""
    table = {NAMED[a] + (255,): NAMED[b] + (255,) for a, b in pairs.items()}
    out = im.copy()
    out.putdata([table.get(p, p) for p in im.getdata()])
    return out


def strip_edge_greens(im, bottom=5, side=3):
    """Remove bits of grass PixelLab drew around a building: leaf-ramp pixels near the bottom or sides."""
    greens = {NAMED[n] for n in ("pine", "moss", "leaf", "grass", "spring")}
    out = im.copy()
    w, h = im.size
    for y in range(h):
        for x in range(w):
            p = out.getpixel((x, y))
            if p[3] and p[:3] in greens and (y >= h - bottom or x < side or x >= w - side):
                out.putpixel((x, y), (0, 0, 0, 0))
    return out


def keep(im, boxes):
    """Erase everything outside the boxes, then any leaf-ramp pixels left in their bottom 6 rows (grass
    tufts at the foot of a wall)."""
    out = Image.new("RGBA", im.size)
    for b in boxes:
        out.paste(im.crop(b), b[:2])
    greens = {NAMED[n] for n in ("pine", "moss", "leaf", "grass", "spring")}
    for x0, y0, x1, y1 in boxes:
        for y in range(max(y0, y1 - 6), y1):
            for x in range(x0, x1):
                if out.getpixel((x, y))[:3] in greens:
                    out.putpixel((x, y), (0, 0, 0, 0))
    return drop_specks(out)


def drop_specks(im, size=12):
    """Erase opaque islands smaller than `size` pixels (bits of a ground outline left after a cut)."""
    a, seen, out = im.getchannel("A"), set(), im.copy()
    w, h = im.size
    for y in range(h):
        for x in range(w):
            if (x, y) in seen or not a.getpixel((x, y)):
                continue
            stack, pts = [(x, y)], []
            seen.add((x, y))
            while stack:
                p = stack.pop()
                pts.append(p)
                for q in ((p[0] + 1, p[1]), (p[0] - 1, p[1]), (p[0], p[1] + 1), (p[0], p[1] - 1)):
                    if 0 <= q[0] < w and 0 <= q[1] < h and q not in seen and a.getpixel(q):
                        seen.add(q)
                        stack.append(q)
            if len(pts) < size:
                for p in pts:
                    out.putpixel(p, (0, 0, 0, 0))
    return out


def fit(im):
    """Trim to the drawing, then pad onto the smallest canvas whose sides are multiples of 16, with at least
    1 px clear on the left and right, standing on the bottom edge (centred)."""
    box = im.getchannel("A").getbbox()
    im = im.crop(box)
    w = -(-(im.width + 2) // 16) * 16
    h = -(-im.height // 16) * 16
    out = Image.new("RGBA", (w, h))
    out.alpha_composite(im, ((w - im.width) // 2, h - im.height))
    return out

def area(name):
    """Every raw picture of a batch (art/pixellab/<name>, and its characters) -> assets/textures/<name>."""
    folder = os.path.join(ART, "pixellab", name)
    for item, args in json.load(open(os.path.join(folder, "spec.json")))["items"].items():
        im = recolour(Image.open(os.path.join(folder, item + ".png")))
        opts = args[3] if len(args) > 3 else {}
        if "keep" in opts:  # [[x0, y0, x1, y1], ...] in raw pixels, ends exclusive: the rest is drawn-in ground
            im = keep(im, opts["keep"])
        if opts.get("drop_green"):  # trees drawn beside it
            im.putdata([(0, 0, 0, 0) if p[:3] in GREENS else p for p in im.getdata()])
            im = drop_specks(im)
        if "trim" in opts:  # [left, bottom, green rows]: drawn-in ground to cut away
            left, bottom, greens = opts["trim"]
            im = im.crop(im.getchannel("A").getbbox())
            im = strip_edge_greens(im, bottom=greens, side=0)
            im = im.crop((left, 0, im.width, im.height - bottom))
        save(fit(im), f"{name}/{item}.png")
    chars = os.path.join(folder, "characters")
    if os.path.isdir(chars):
        for f in sorted(f for f in os.listdir(chars) if f.endswith(".png")):
            save(recolour(Image.open(os.path.join(chars, f))), f"{name}/characters/{f}")


def shared():
    for root, _, files in os.walk(os.path.join(ART, "shared")):
        for f in files:
            src = os.path.join(root, f)
            dst = os.path.join(OUT, os.path.relpath(src, os.path.join(ART, "shared")))
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            shutil.copyfile(src, dst)


def night_window():
    """The rooms' window, with the night outside."""
    day = Image.open(os.path.join(OUT, "window.png")).convert("RGBA")
    save(swap(day, {"mist": "dusk", "ice": "dusk", "sky": "night", "dusk": "night"}), "rooms/window_night.png")
    im, d = canvas(32, 32)  # broken: a dark hole with teeth of glass
    im.alpha_composite(swap(day, {"mist": "ink", "ice": "ink", "sky": "ink", "dusk": "ink"}))
    save(im, "rooms/window_broken.png")


def cell_door():
    im, d = canvas(32, 48)
    box(d, 2, 4, 29, 47, "slate")
    d.rectangle((5, 7, 26, 47), fill=px("ink"))
    # the bicycle in it: two wheels and a frame
    for cx in (10, 21):
        d.ellipse((cx - 4, 35, cx + 4, 43), outline=px("stone"))
    d.line((10, 39, 14, 32, 20, 32, 21, 39), fill=px("brick"))
    d.line((14, 32, 16, 39, 20, 32), fill=px("brick"))
    d.line((12, 30, 15, 30), fill=px("oak"))
    for x in (6, 11, 16, 21, 26):
        d.line((x, 7, x, 47), fill=px("ash"))
        d.line((x + 1, 7, x + 1, 47), fill=px("stone"))
    d.rectangle((4, 24, 27, 26), fill=px("stone"), outline=px("slate"))
    save(im, "rooms/cell_door.png")


def door(name, fill, light, w=26, h=40, iron=False):
    im, d = canvas(32, 48)
    x0 = (32 - w) // 2
    box(d, x0 - 2, 48 - h - 3, x0 + w + 1, 47, "slate" if iron else "oak")
    box(d, x0, 48 - h, x0 + w - 1, 47, fill, light=light)
    for x in range(x0 + 6, x0 + w - 2, 6):
        d.line((x, 48 - h + 2, x, 46), fill=px("ink" if iron else "bark"))
    if iron:
        for y in (48 - h + 6, 38):
            for x in range(x0 + 3, x0 + w - 2, 4):
                d.point((x, y), fill=px("ash"))
    d.rectangle((x0 + w - 6, 28, x0 + w - 5, 30), fill=px("gold"), outline=None)
    save(im, name)


def umbrella_stands():
    for full in (True, False):
        im, d = canvas(32, 32)
        if full:
            # rolled and wet, handle up; one rib sticks out sideways where it broke
            d.polygon([(13, 8), (18, 8), (19, 22), (12, 22)], fill=px("shadow"), outline=px("ink"))
            d.line((15, 10, 14, 21), fill=px("slate"))
            d.line((16, 1, 16, 8), fill=px("oak"))
            d.arc((16, 0, 21, 6), 180, 360, fill=px("oak"))
            d.line((18, 12, 25, 6), fill=px("ash"))
            d.line((25, 6, 26, 10), fill=px("ash"))
            d.polygon([(18, 13), (25, 8), (22, 15)], fill=px("shadow"))
            d.point((11, 25), fill=px("ice"))
        box(d, 9, 18, 22, 31, "amber", light="gold")
        d.ellipse((9, 16, 22, 20), fill=px("bark"), outline=px("ink"))
        if full:
            d.rectangle((13, 14, 18, 19), fill=px("shadow"))
        for y in (23, 28):
            d.line((10, y, 21, y), fill=px("timber"))
        save(im, "rooms/umbrella_stand%s.png" % ("" if full else "_empty"))


def small_things():
    im, d = canvas(32, 16)  # the note on its mat
    box(d, 3, 4, 28, 14, "brick")
    d.rectangle((5, 6, 26, 12), outline=px("flame"))
    save(im, "rooms/mat.png")
    im, d = canvas(32, 32)
    d.polygon([(11, 23), (20, 21), (22, 27), (13, 29)], fill=px("bone"), outline=px("ink"))
    d.line((14, 25, 18, 24), fill=px("slate"))
    d.line((15, 27, 19, 26), fill=px("slate"))
    save(im, "rooms/note.png")
    im, d = canvas(32, 32)  # wet footprints
    for x, y in ((8, 4), (15, 9), (9, 15), (16, 20), (10, 26)):
        d.ellipse((x, y, x + 3, y + 4), fill=px("dusk"))
        d.point((x + 1, y + 1), fill=px("ice"))
    save(im, "rooms/prints.png")
    im, d = canvas(32, 16)  # the clockmaker's account book, and the wire tray
    d.polygon([(4, 4), (16, 6), (28, 4), (28, 13), (16, 15), (4, 13)], fill=px("bone"), outline=px("ink"))
    d.line((16, 6, 16, 14), fill=px("ash"))
    for y in (7, 9, 11):
        d.line((7, y, 13, y + 1), fill=px("stone"))
        d.line((19, y + 1, 25, y), fill=px("stone"))
    save(im, "rooms/ledger.png")
    im, d = canvas(32, 16)
    box(d, 5, 5, 26, 14, "timber", light="straw")
    box(d, 9, 3, 22, 8, "bone")
    save(im, "rooms/tray.png")
    im, d = canvas(48, 32)  # a crack in the wall, with water coming out of it
    for i, (x, y) in enumerate(((20, 2), (24, 7), (21, 12), (26, 17), (23, 23))):
        d.line((x, y, x + (4 if i % 2 == 0 else -3), y + 5), fill=px("ink"), width=3)
    for x in (22, 25, 27):
        d.line((x, 12, x + 1, 31), fill=px("ice"))
    d.line((24, 16, 24, 31), fill=px("mist"))
    for k, y in enumerate((8, 14, 20)):  # chalk marks
        d.line((34, y, 39, y), fill=px("bone"))
        d.line((41, y, 43, y), fill=px("ash"))
    save(im, "rooms/crack.png")


def masonry(d, x0, y0, x1, y1, fill="slate", seam="shadow", light="stone"):
    d.rectangle((x0, y0, x1, y1), fill=px(fill))
    for i, y in enumerate(range(y0, y1 + 1, 10)):
        d.line((x0, y, x1, y), fill=px(seam))
        for x in range(x0 + (i % 2) * 12, x1 + 1, 24):
            d.line((x, y, x, min(y + 9, y1)), fill=px(seam))
            if (x * 7 + y * 3) % 5 == 0 and x + 8 < x1:
                d.line((x + 2, y + 2, x + 8, y + 2), fill=px(light))


def dam_wall():
    """The dam from below, the whole width of its map: the overflow coming down the west end into the river, and at the east end the
    sluice's arch, where the mill race begins."""
    w, h = 736, 128
    im, d = canvas(w, h)
    masonry(d, 0, 12, w - 1, h - 1)
    d.rectangle((0, 4, w - 1, 11), fill=px("stone"), outline=px("ink"))  # the walk along the top
    for x in range(4, w, 16):  # its rail
        d.line((x, 0, x, 4), fill=px("ash"))
    d.line((0, 0, w - 1, 0), fill=px("ash"))
    for x in range(140, w, 96):  # buttresses
        if not 250 < x < 330 and not 630 < x < 710:
            d.rectangle((x, 12, x + 9, h - 1), fill=px("stone"), outline=px("shadow"))
            d.line((x + 2, 13, x + 2, h - 2), fill=px("ash"))
    for x in range(70, 108):  # the overflow
        for y in range(6, h):
            k = (x * 5 + y + (x * x) % 7 * 3) % 11
            d.point((x, y), fill=px("mist" if k < 2 else "ice" if k < 5 else "sky"))
    d.line((0, h - 1, w - 1, h - 1), fill=px("ink"))
    d.pieslice((640, 84, 688, 140), 180, 360, fill=px("stone"), outline=px("ink"))  # the sluice
    d.pieslice((646, 90, 682, 140), 180, 360, fill=px("ink"))
    d.rectangle((646, 114, 682, h - 1), fill=px("ink"))
    d.rectangle((640, 112, 645, h - 1), fill=px("stone")), d.rectangle((683, 112, 688, h - 1), fill=px("stone"))
    for x in range(647, 682):
        for y in range(118, h):
            if (x * 3 + y * 5) % 7 < 4:
                d.point((x, y), fill=px("dusk" if (x + y) % 3 else "sky"))
    save(im, "town/dam_wall.png")


def dam_steps():
    im, d = canvas(48, 128)
    d.rectangle((2, 0, 45, 127), fill=px("shadow"), outline=px("ink"))
    for y in range(6, 126, 6):
        d.rectangle((6, y, 41, y + 3), fill=px("ash"))
        d.line((6, y + 4, 41, y + 4), fill=px("slate"))
    for x in (3, 43):
        d.line((x, 0, x, 127), fill=px("stone"))
        d.line((x + 1, 0, x + 1, 127), fill=px("ash"))
    save(im, "town/dam_steps.png")


def rib():
    im, d = canvas(16, 48)
    box(d, 3, 0, 12, 47, "stone", edge="ink", light="ash")
    d.line((5, 1, 5, 46), fill=px("ash"))
    for y in range(6, 46, 8):
        d.point((8, y), fill=px("shadow"))
    save(im, "rooms/rib.png")


def pieces():
    """What is put together from two pictures, or drawn small."""
    im = T("rooms/workbench.png")
    im.alpha_composite(T("rooms/ledger.png"), (8, 5))
    save(im, "rooms/workbench_ledger.png")
    im = T("rooms/post_counter.png")
    im.alpha_composite(T("rooms/tray.png"), (26, 0))
    save(im, "rooms/post_counter.png")
    im, d = canvas(16, 24)  # a caged lamp on a wall
    box(d, 4, 4, 11, 16, "gold", light="bone")
    d.line((6, 5, 6, 15), fill=px("slate"))
    d.line((9, 5, 9, 15), fill=px("slate"))
    d.rectangle((5, 1, 10, 3), fill=px("slate"), outline=px("ink"))
    save(im, "rooms/work_light.png")
    im, d = canvas(16, 32)  # the gauge board
    box(d, 3, 2, 12, 31, "bone")
    for y in range(6, 30, 4):
        d.line((4, y, 7, y), fill=px("slate"))
    d.line((4, 14, 11, 14), fill=px("flame"))
    save(im, "town/gauge.png")
    for k, dx in enumerate((-4, 0, 4)):  # the pendulum in the clock's works
        im, d = canvas(20, 22)
        d.line((10, 0, 10 + dx, 16), fill=px("straw"))
        d.ellipse((7 + dx, 14, 13 + dx, 20), fill=px("gold"), outline=px("oak"))
        save(im, f"rooms/pendulum_{k}.png")


FACE, FACE_R = buildings.FACE, buildings.FACE_R  # the clock's face on clock_tower.png


def clock_face(minute):
    """The tower clock's face at so many minutes past eleven: the long hand ink, the short one slate."""
    im, d = canvas(2 * FACE_R + 1, 2 * FACE_R + 1)
    d.ellipse((0, 0, 2 * FACE_R, 2 * FACE_R), fill=px("bone"), outline=px("ash"))
    for k in range(12):
        a = math.pi * k / 6
        im.putpixel((round(FACE_R + (FACE_R - 1) * math.sin(a)), round(FACE_R - (FACE_R - 1) * math.cos(a))), px("ink" if k % 3 == 0 else "stone"))
    for turn, length, colour in (((11 + minute / 60) / 12, 4, "slate"), (minute / 60, 6, "ink")):
        a = 2 * math.pi * turn
        for k in range(length * 2 + 1):
            im.putpixel((round(FACE_R + k / 2 * math.sin(a)), round(FACE_R - k / 2 * math.cos(a))), px(colour))
    return im


def set_clock(im, x, y, minute):
    """Set the clock of a tower drawn at (x, y) in `im`."""
    im.paste(clock_face(minute), (x + FACE[0] - FACE_R, y + FACE[1] - FACE_R))


def clock_faces():
    """One for every five minutes of the hour, which the game lays over the tower."""
    for k in range(12):
        save(clock_face(k * 5), f"town/clock/{k}.png")


def pin_holes():
    """PixelLab leaves one- to three-pixel holes in a drawing that the ground shows through: filled with what is next to them."""
    for root, _, files in os.walk(OUT):
        for f in files:
            path = os.path.relpath(os.path.join(root, f), OUT)
            if not f.endswith(".png") or any(o in path for o in OPEN):
                continue
            im = Image.open(os.path.join(root, f)).convert("RGBA")
            found = holes(im, 3) if im.width <= 200 else []
            for patch in found:
                for x, y in sorted(patch):
                    im.putpixel((x, y), im.getpixel((x - 1, y)))
            if found:
                im.save(os.path.join(root, f))


def outlined(im):
    """With its silhouette in ink: oak furniture stands out from an oak wall, and nothing is cut off at the edge of its picture."""
    out, solid = im.copy(), lambda x, y: 0 <= x < im.width and 0 <= y < im.height and im.getpixel((x, y))[3]
    for y in range(im.height):
        for x in range(im.width):
            if solid(x, y) and not all(solid(x + dx, y + dy) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                out.putpixel((x, y), px("ink"))
    return out


def redraw():
    """PixelLab's pictures of what is laid out in code (redraw.py), in place of the layouts."""
    folder = os.path.join(ART, "pixellab", "redrawn")
    for name in json.load(open(os.path.join(folder, "spec.json")))["items"]:
        im = outlined(drop_specks(recolour(Image.open(os.path.join(folder, name + ".png")))))
        if name == "town/mill":  # white water where the wheel dips in
            x0, x1 = buildings.MILL_WHEEL[0], buildings.MILL_WHEEL[0] + T("town/wheel_0.png").width
            for x in range(x0 + 1, x1 - 1):
                im.putpixel((x, im.height - 1), px("mist" if x % 3 else "ice"))
        if name == "town/wheel":  # its frames side by side
            for k in range(5):
                save(im.crop((k * (im.width // 5), 0, (k + 1) * (im.width // 5), im.height)), f"town/wheel_{k}.png")
            os.remove(os.path.join(OUT, "town", "wheel.png"))
        else:
            save(im, name + ".png")


def main(redrawn=True):
    shutil.rmtree(OUT, ignore_errors=True)
    shared()
    for name in ("town", "rooms"):
        area(name)
    night_window()
    cell_door()
    door("rooms/back_door.png", "timber", "straw")
    door("town/gallery_door.png", "slate", "stone", iron=True)
    umbrella_stands()
    small_things()
    buildings.main()
    props.main()
    dam_wall()
    dam_steps()
    rib()
    if redrawn:
        redraw()
    pieces()
    pin_holes()
    clock_faces()
