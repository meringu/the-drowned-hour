"""Quality checks for pictures. Prints one line per problem; exit code 1 if any.

python3 tools/art/qc.py                           every built texture (make.py ends with this)
- floating: a line under a sprite, cut off from it by an empty row
- holes: see-through pixels shut in by a drawing (all but the ones meant, OPEN), where the ground would show through
- cut: a side of a drawing that ends without an outline, where its picture was cut off
- unused: a picture nothing names
- scale: what people live in, stand under or walk through is taller than they are (HEADROOM)

python3 tools/art/qc.py art/pixellab/town   raw pictures from PixelLab
- cropped: opaque pixels on the top, left or right edge of the canvas (the bottom edge is the ground line)
- small: on canvases of 32 px and up, the drawing fills less than 85% of the canvas height
- colours: more than 24 distinct colours (busy)
- ground: a drawn-in ground patch: the bottom rows of a big sprite are mostly ground colours, or spread wider than the
  body above them"""
import os, sys
from PIL import Image
from common import TEX

def check(path):
    from recolour import recolour
    im = recolour(Image.open(path))
    w, h = im.size
    a = im.getchannel("A")
    box = a.getbbox()
    if not box:
        return ["empty"]
    problems = []
    edges = {"top": [(x, 0) for x in range(w)], "left": [(0, y) for y in range(h)],
             "right": [(w - 1, y) for y in range(h)]}
    touched = [n for n, pts in edges.items() if sum(1 for p in pts if a.getpixel(p) > 0) > 1]
    if touched:
        problems.append("cropped " + "/".join(touched))
    bw, bh = box[2] - box[0], box[3] - box[1]
    if min(w, h) >= 32 and bh < 0.85 * h:
        problems.append(f"small {bw}x{bh} in {w}x{h}")
    if min(w, h) >= 32:
        problems += ground(im, box)
    n = len({p[:3] for p in im.getdata() if p[3]})
    if n > 24:
        problems.append(f"colours {n}")
    return problems

def ground(im, box):
    from palette import NAMED
    soil = {NAMED[n] for n in ("pine", "moss", "leaf", "grass", "spring", "straw", "sand", "oak")}
    a = im.getchannel("A")
    rows = {y: [x for x in range(box[0], box[2]) if a.getpixel((x, y))] for y in range(box[1], box[3])}
    bottom = [y for y in rows if y >= box[3] - 4]
    pts = [(x, y) for y in bottom for x in rows[y]]
    out = []
    if pts and sum(im.getpixel(p)[:3] in soil for p in pts) > 0.4 * len(pts):
        out.append("ground: bottom rows are mostly grass/dirt colours")
    width = lambda y: (rows[y][-1] - rows[y][0] + 1) if rows[y] else 0
    body = sorted(width(y) for y in rows if box[1] + (box[3] - box[1]) // 2 <= y < box[3] - 6)
    if body and max(width(y) for y in bottom) > 1.12 * body[len(body) // 2] + 2:
        out.append("ground: bottom rows wider than the body (a slab?)")
    return out


def floating(im, box):
    """Pixels in the bottom rows with an empty row between them and the body."""
    a = im.getchannel("A").crop(box)
    rows = [any(a.getpixel((x, y)) for x in range(a.width)) for y in range(a.height)]
    filled = [y for y, r in enumerate(rows) if r]
    if not filled:
        return False
    last = filled[-1]
    gap = any(not rows[y] for y in range(max(0, last - 3), last))
    return gap and any(rows[y] for y in range(max(0, last - 8), max(0, last - 3)))


def floating_all(tex):
    found = []
    for root, _, files in os.walk(tex):
        for f in sorted(files):
            path = os.path.join(root, f)
            if not f.endswith(".png") or "/tiles" in path or "/ui" in path:
                continue
            im = Image.open(path).convert("RGBA")
            if floating(im, (0, 0, im.width, im.height)):
                found.append(f"{os.path.relpath(path, tex)}: floating line under the sprite")
    return found


PERSON = 26
HEADROOM = {"back_door": 36, "gallery_door": 36, "cell_door": 40, "lamp_post": 36, "bus.png": 40, "town/bus_stop": 40}  # how tall its drawing is at least
SMALLER = {"crate": 16, "barrel": 18, "umbrella_stand": 32}  # and what must stay below a person


def cut(tex):
    """Drawings cut off flat: a long straight side whose pixels aren't an outline."""
    from palette import NAMED
    dark = {NAMED[n] for n in ("ink", "shadow", "bark", "pine", "wine", "oak", "slate", "night", "bruise", "moss")}
    found = []
    for path, im in pictures(tex):
        if any(o in path for o in OPEN + ("window", "rug", "wheel_", "dam_", "plot", "clock/", "hedge", "gauge", "rib", "mat", "pipes")):
            continue
        a = im.getchannel("A")
        x0, y0, x1, y1 = a.getbbox()
        for side, line in {"left": [(x0, y) for y in range(y0, y1)], "right": [(x1 - 1, y) for y in range(y0, y1)],
                           "top": [(x, y0) for x in range(x0, x1)]}.items():
            pale = sum(1 for p in line if a.getpixel(p) and im.getpixel(p)[:3] not in dark)
            if len(line) >= 12 and pale > 0.25 * len(line):
                found.append(f"{path}: cut off on the {side}")
    return found


def unused(tex):
    """Pictures no map, script or line of the game names."""
    import glob, re
    root = os.path.join(tex, "..", "..")
    named = "".join(open(f).read() for f in glob.glob(f"{root}/src/**/*.rs", recursive=True) + glob.glob(f"{root}/assets/maps/*.json")
                    + glob.glob(f"{root}/tools/art/*.py"))
    return [f"{path}: nothing uses it" for path, _ in pictures(tex)
            if not any(o in path for o in ("tiles", "ui", "characters")) and not re.search(r"\b" + re.escape(os.path.basename(path)[:-4].rstrip("0123456789")), named)]


def pictures(tex):
    for root, _, files in os.walk(tex):
        for f in sorted(files):
            if f.endswith(".png"):
                yield os.path.relpath(os.path.join(root, f), tex), Image.open(os.path.join(root, f)).convert("RGBA")


def scale(tex):
    found = []
    for root, _, files in os.walk(tex):
        for f in sorted(files):
            if not f.endswith(".png"):
                continue
            path = os.path.relpath(os.path.join(root, f), tex)
            box = Image.open(os.path.join(root, f)).convert("RGBA").getchannel("A").getbbox()
            tall = box[3] - box[1] if box else 0
            named = lambda part: f.startswith(part) or path == part
            found += [f"{path}: {tall} px tall, needs {least} (a person is {PERSON})" for part, least in HEADROOM.items() if named(part) and tall < least]
            found += [f"{path}: {tall} px tall, at most {most} (a person is {PERSON})" for part, most in SMALLER.items() if named(part) and tall > most]
    return found


GAPS = ("key_hook", "bench", "stepladder", "ladder", "kegs", "lever", "night_table", "sickbed", "stove", "handcart", "pump", "winch", "bar", "inn_table", "police_desk",
        "stranger_")  # rungs, handles, rails and legs, with the ground showing between them
OPEN = ("tiles", "ui", "scenes", "hedge", "reeds", "_walk", "race_gate", "clocks", "crack", "prints", "clockwork", "pendulum")  # drawings in pieces


def holes(im, most):
    """See-through patches of up to `most` pixels shut in by a drawing."""
    a = im.getchannel("A").load()
    seen, found = set(), []
    for y in range(im.height):
        for x in range(im.width):
            if a[x, y] or (x, y) in seen:
                continue
            patch, todo, edge = {(x, y)}, [(x, y)], False
            while todo:
                cx, cy = todo.pop()
                for n in ((cx + 1, cy), (cx - 1, cy), (cx, cy + 1), (cx, cy - 1)):
                    if not (0 <= n[0] < im.width and 0 <= n[1] < im.height):
                        edge = True
                    elif not a[n] and n not in patch:
                        patch.add(n)
                        todo.append(n)
            seen |= patch
            if not edge and len(patch) <= most:
                found.append(patch)
    return found


def holes_all(tex):
    found = []
    for root, _, files in os.walk(tex):
        for f in sorted(files):
            path = os.path.relpath(os.path.join(root, f), tex)
            if f.endswith(".png") and not any(o in path for o in OPEN + GAPS):
                im = Image.open(os.path.join(tex, path)).convert("RGBA")
                if im.width <= 200 and holes(im, 400):
                    found.append(f"{path}: a hole")
    return found


def main():
    """Every check of the built textures; exits with the problems if there are any."""
    found = [p for check_all in (holes_all, scale, floating_all, cut, unused) for p in check_all(TEX)]
    if found:
        raise SystemExit("\n".join(found))
    print("qc: ok")


def raw(folder):
    """The checks of a folder of raw PixelLab pictures, before they are built."""
    bad = [f"{os.path.relpath(os.path.join(root, f), folder)}: {p}" for root, _, files in os.walk(folder)
           for f in sorted(files) if f.endswith(".png") and "/characters" not in root for p in check(os.path.join(root, f))]
    if bad:
        raise SystemExit("\n".join(bad))


if __name__ == "__main__":
    raw(sys.argv[1]) if len(sys.argv) > 1 else main()
