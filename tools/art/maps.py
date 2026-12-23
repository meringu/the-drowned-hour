"""Game maps from tools/art/levels.py: checked, then written where the game reads them.

python3 tools/art/maps.py    -> assets/maps/<level>/ground.png, assets/maps/<level>.json, docs/maps/<level>.png

The JSON is in the game's coordinates: pixels from the map's bottom-left corner, y up. Objects stand with their
bottom-left corner at (x, y); `foot` is the part of the ground they block ([x0, y0, x1, y1]). Flat things (rugs,
windows, the jetty, fences) are drawn into the ground image instead. `blocked` lists the 16 px cells nothing walks
on (water, walls, fences), bottom row first, one string per row. `exits` are spots that lead to another map, arriving
at `arrive`; `things` are spots you can look at. `extras` are things
that come and go as the story says. A map in the dark also has `dark`, a sheet drawn over everything on it, clear round its lights.
"""
import json, os, sys
from PIL import Image
from common import MAP_IMAGES, ROOT, T, scale
from palette import NAMED
from buildings import FACE, FACE_R, MILL_WHEEL
from levels import FLAT, LEVELS, exit_zone, foot, layout_problems, world_problems
import world


# object name -> (what turns, its box's top-left inside the object's sprite, frames)
ANIMS = {"mill": ("wheel", *MILL_WHEEL, [f"town/wheel_{k}.png" for k in range(5)]),
         "clockwork": ("pendulum", 22, 40, [f"rooms/pendulum_{k}.png" for k in (0, 1, 2, 1)]),
         "clock_tower": ("clock", FACE[0] - FACE_R, FACE[1] - FACE_R, [f"town/clock/{k}.png" for k in range(12)])}

NIGHT = (0x12, 0x14, 0x30)
SHADE = (0, 200, 228)  # the night's alpha: lit, one step out, two steps out. The game blends in linear light, which makes a
# dark colour paler than the same alpha blended in sRGB: these are set for the game (dark() shows it)


def overlay(s):
    """A map in the dark gets one sheet of night drawn over everything on it, ground, objects and people alike: clear round each
    light (x, y, how far it reaches), darker a step out, darkest beyond, dithered at each edge. None for a lit room."""
    if not getattr(s, "dark", False):
        return None
    im = Image.new("RGBA", (s.w, s.h), (0, 0, 0, 0))
    px = im.load()
    for y in range(s.h):
        for x in range(s.w):
            far = min((((x - lx) ** 2 + (y - ly) ** 2) ** 0.5 + (3 if (x + y) % 2 else -3)) / r for lx, ly, r in s.lights)
            k = 0 if far < 1 else 1 if far < 1.8 else 2
            if k:
                px[x, y] = NIGHT + (SHADE[k],)
    return im


def dark(s, im):
    """`im` as the game shows it: the dark sheet laid over it, blended in linear light like the game."""
    sheet = overlay(s)
    if sheet is None:
        return im
    lin = [((c / 255) / 12.92 if c / 255 <= 0.04045 else ((c / 255 + 0.055) / 1.055) ** 2.4) for c in range(256)]
    srgb = lambda v: round(255 * (12.92 * v if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055))
    out = im.convert("RGBA").copy()
    po, ps = out.load(), sheet.load()
    for y in range(s.h):
        for x in range(s.w):
            r, g, b, a = ps[x, y]
            if a:
                k = a / 255
                p = po[x, y]
                po[x, y] = tuple(srgb(lin[d] * (1 - k) + lin[c] * k) for d, c in zip(p[:3], (r, g, b))) + (p[3],)
    return out


def build(name):
    level = LEVELS[name]()
    s = level.scene
    im, problems = s.render(people=level.people + [e[:4] for e in level.extras])
    im = dark(s, im)
    problems += layout_problems(level)
    return level, im, problems


def arrival(levels, to, door):
    """Where you stand after going through a door into `to`: just inside a room's front gap, or just in
    front of a building's door in town."""
    target = levels[to]
    if door in target.arrivals:  # a level that names where you step out (its spot below the door is a scene's)
        return target.arrivals[door]
    for x, y, t, d in target.exits:
        if d == door:  # the matching exit back: step off it, in from a map's side edge, up from a room's front gap,
            # else down
            if x < 24:
                return (x + 20, y)
            if x > target.scene.w - 24:
                return (x - 20, y)
            if y < 24:
                return (x, y + 20)
            front_gap = y > target.scene.h - 24
            return (x, y - 20) if front_gap else (x, y + 18)
    raise SystemExit(f"{to} has no way back through {door}")


def flat_things(s):
    return [o for o in s.objects if o[0] in FLAT]


def draw_ground(s):
    """The ground with everything flat on it."""
    ground, _ = s.ground()
    for n, spr, x, b in flat_things(s):
        ground.alpha_composite(spr, (x, b - spr.height))
    s.fences(ground)
    return ground


def export(name, level, levels):
    s = level.scene
    flat = flat_things(s)
    ground = draw_ground(s)
    sheet = overlay(s)
    H = s.h
    up = lambda r: [r[0], H - r[3], r[2], H - r[1]]  # level rect (y down) -> game rect (y up)
    objects = []
    for n, spr, x, b in s.objects:
        if (n, spr, x, b) in flat:
            continue
        o = {"name": n, "sprite": "textures/" + spr.path, "x": x, "y": H - b, "w": spr.width, "h": spr.height}
        f = foot(n, spr, x, b)
        if f:
            o["foot"] = up(f)
        objects.append(o)
    grid = level.blocked_grid(feet=False)
    for cx, cy in s.fence:
        grid[cy][cx] = True
    blocked = ["".join("#" if c else "." for c in row) for row in reversed(grid)]  # bottom row first
    exits = []
    for x, y, to, door in level.exits:
        bx, by = arrival(levels, name, door)
        e = {"x": x, "y": H - y, "to": to, "door": door, "zone": up(exit_zone(level, x, y, door)), "back": [bx, H - by]}
        if to in levels:
            ax, ay = arrival(levels, to, door)
            e["arrive"] = [ax, levels[to].scene.h - ay]
        exits.append(e)
    data = {"width": s.w, "height": H, "ground": f"maps/{name}/ground.png",
            "spawn": [level.spawn[0], H - level.spawn[1]], "blocked": blocked, "objects": objects,
            "people": [{"name": n, "sprite": "textures/" + p, "x": x, "y": H - y,
                        **({"up": level.raised[n]} if n in level.raised else {})} for n, p, x, y in level.people],
            "exits": exits, "things": [{"name": n, "x": x, "y": H - y} for n, x, y in level.things],
            "extras": [{"name": n, "sprite": "textures/" + p, "x": x, "y": H - y, "w": T(p).width, "h": T(p).height, "blocks": blocks}
                       for n, p, x, y, blocks in level.extras]}
    # flat things are part of the ground image, but the game must know where their pictures are to take a tap on them
    data["flat"] = [{"name": n, "sprite": "", "x": x, "y": H - b, "w": spr.width, "h": spr.height}
                    for n, spr, x, b in flat]
    # things that move: frames laid over
    # an object, which the game steps through while the story says it moves (Story::animated), else shows frame 0
    anims = []
    for n, spr, x, b in s.objects:
        if n in ANIMS:
            what, ox, oy, frames = ANIMS[n]
            fw, fh = Image.open(os.path.join(ROOT, "assets", "textures", frames[0])).size
            anims.append({"name": what, "x": x + ox, "y": H - (b - spr.height + oy + fh), "base": H - b,
                          "frames": ["textures/" + f for f in frames]})
    if anims:
        data["animations"] = anims
    if getattr(s, "stream", None):  # a river's channel, where ripples run while it flows (Story::flowing)
        x0, x1 = s.stream
        skip = [[H - b, H - b + spr.height] for n, spr, x, b in flat if x < x1 and x + spr.width > x0]
        skip += [[H - y, H - y + T(p).height] for n, p, x, y, _ in level.extras if x0 < x < x1]
        if getattr(s, "stream_end", None):  # it turns off sideways below here
            skip.append([0, H - s.stream_end])
        data["stream"] = {"x": [x0, x1], "skip": sorted(skip)}
    d = os.path.join(ROOT, "assets", "maps")
    os.makedirs(os.path.join(d, name), exist_ok=True)
    ground.save(os.path.join(d, name, "ground.png"))
    if sheet is not None:
        data["dark"] = f"maps/{name}/dark.png"
        sheet.save(os.path.join(d, name, "dark.png"))
    with open(os.path.join(d, f"{name}.json"), "w") as f:
        json.dump(data, f, separators=(",", ":"))
    return data


def main(names=()):
    names = names or list(LEVELS)
    built = {name: build(name) for name in LEVELS}
    problems = [f"{name}: {p}" for name in names for p in built[name][2]]
    os.makedirs(MAP_IMAGES, exist_ok=True)
    for name in names:
        scale(built[name][1], 2).save(os.path.join(MAP_IMAGES, f"{name}.png"))
    levels = {n: b[0] for n, b in built.items()}
    world.draw({n: b[1] for n, b in built.items()})
    problems += world_problems(levels, world.minutes())
    if problems:
        raise SystemExit("\n".join(problems))
    for name in names:
        export(name, built[name][0], levels)


if __name__ == "__main__":
    main(sys.argv[1:])
