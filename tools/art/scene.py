"""A map's ground and everything standing on it (Scene): what levels.py's maps are built on.

The ground is painted on a vertex grid (Wang corners): terrain(x, y) names the terrain at vertex (x, y) and tile
(x, y) reads its four corners. Two terrains may only meet where a tileset joins them; anything else is reported.

Paths are routes, not painted areas: each route is a list of vertices joined by straight runs, 1 or 2 vertices wide.
Every route end must be on the map edge, at an entrance (a door, a gate, a bridge or jetty end) or on another route,
so a path never stops in the grass or runs into the side of a building.
"""
from PIL import Image
from common import T, VH, VW, wang
from ground import pick
from palette import NAMED, RAMPS

COLS, ROWS = VW // 16, -(-VH // 16)  # tiles on screen; vertices run 0..COLS, 0..ROWS
PAIRS = {  # tileset: (terrain at "upper" corners, terrain at "lower" corners)
    "grass_path": ("grass", "dirt"), "water_grass": ("grass", "water"),
}
BLOCKED = {"water"}  # nothing stands here but IN_WATER things
# Entrances in sprite pixels from the sprite's left and bottom edge (bottom = 0, up is positive).
ENTRANCES = {"mill": [(28, 11)], "inn": [(64, 0)], "post_office": [(26, 0)], "police_station": [(56, 0)], "clock_tower": [(24, 0)],
             "surgery": [(56, 0)], "row_house": [(27, 0)], "row_house_b": [(52, 0)], "cottage": [(29, 0)],
             "gallery_door": [(16, -4)], "dam_steps": [(24, -4)]}
BACK_DOORS = {"police_station": (56, 80)}  # out of sight behind the building: a path may end there
WALKABLE = set()  # may sit on paths and water
IN_WATER = {"rowboat", "dam_wall", "dam_steps"}
AFLOAT = {"rowboat"}  # on the water all round
# Where a sprite meets the ground, if not along its whole bottom row: (x0, x1, rows up from the bottom, "land" or
# "water"). The mill's walls stand 11 px up on the bank and its wheel's bottom rows hang in the river.
BASES = {"mill": [(6, 89, 11, "land"), (93, 110, 0, "water")]}
WATERLINE = 3  # rows of a wet base hidden under the water, with a foam line on top


def cobble(im, where):
    """Turn the earth roads where where(x, y) is true into cobbled streets: the same shapes, in stone, laid in courses."""
    earth = {NAMED["straw"]: "stone", NAMED["sand"]: "stone", NAMED["timber"]: "slate", NAMED["oak"]: "slate"}
    px = im.load()
    for y in range(im.height):
        for x in range(im.width):
            new = earth.get(px[x, y][:3])
            if not new or not where(x, y):
                continue
            row, along = y // 5, (x + (y // 5 % 2) * 4) % 8
            if new == "stone" and (y % 5 == 4 or along == 7):
                new = "slate"
            elif new == "stone" and y % 5 == 0 and (x // 8 * 5 + row * 3) % 7 == 0 and along < 5:
                new = "ash"
            px[x, y] = NAMED[new] + (255,)


def route_vertices(route, width):
    pts = set()
    for (x0, y0), (x1, y1) in zip(route, route[1:]):
        for x in range(min(x0, x1), max(x0, x1) + 1):
            for y in range(min(y0, y1), max(y0, y1) + 1):
                for k in range(width):
                    pts.add((x, y + k) if y0 == y1 else (x + k, y))
    if len(route) == 1:
        pts.add(route[0])
    return pts

class Scene:
    def __init__(self, base, path="dirt", cols=COLS, rows=ROWS, w=VW, h=VH):
        self.cols, self.rows, self.w, self.h = cols, rows, w, h
        self.base, self.path, self.areas, self.routes, self.objects, self.fence = base, path, [], [], [], set()
        self.gates = set()  # fence cells left open, joined to the fence on either side

    def terrain(self, x, y):
        for name, test in reversed(self.areas):
            if test(x, y):
                return name
        for r, w in self.routes:
            if (x, y) in route_vertices(r, w):
                return self.path
        return self.base

    def ground(self):
        sets = {n: (wang(n), *PAIRS[n]) for n in PAIRS}
        strip = lambda n: [T(f"tiles/{n}_variants.png").crop((i * 16, 0, i * 16 + 16, 16)) for i in range(6)]
        plain = {n: strip(n) for n in ("grass", "dirt", "water")}
        im, problems = Image.new("RGBA", (self.cols * 16, self.rows * 16)), []
        tv = {(x, y): self.terrain(x, y) for x in range(self.cols + 1) for y in range(self.rows + 1)}
        for y in range(self.rows):
            for x in range(self.cols):
                cs = [tv[(x, y)], tv[(x + 1, y)], tv[(x, y + 1)], tv[(x + 1, y + 1)]]
                kinds = set(cs)
                if len(kinds) == 1:
                    tile = pick(plain[cs[0]], x, y)
                else:
                    match = [(tiles, up) for tiles, up, low in sets.values() if kinds == {up, low}]
                    if not match:
                        problems.append(f"no transition for {'/'.join(sorted(kinds))} at tile ({x}, {y})")
                        tile = plain[cs[0]][0]
                    else:
                        tiles, up = match[0]
                        tile = tiles[tuple(c == up for c in cs)]
                im.alpha_composite(tile, (x * 16, y * 16))
        if getattr(self, "paved", None):
            cobble(im, self.paved)
        return im.crop((0, 0, self.w, self.h)), problems

    def put(self, name, sprite, x, bottom):
        im = T(sprite) if isinstance(sprite, str) else sprite
        if isinstance(sprite, str):
            im.path = sprite  # maps.py writes it for the game
        self.objects.append((name, im, x, bottom))

    def entrances(self):
        return [(x + ex, b - ey, n) for n, s, x, b in self.objects for ex, ey in ENTRANCES.get(n, [])]

    def check(self, ground):
        problems = []
        wet_colours = {NAMED[n] for n in ("night", "dusk", "sky", "ice", "mist", "bone")}
        is_wet = lambda px, py: 0 <= px < self.w and 0 <= py < self.h and ground.getpixel((px, py))[:3] in wet_colours
        ents = self.entrances()
        backs = [(x + BACK_DOORS[n][0], b - BACK_DOORS[n][1], n) for n, _, x, b in self.objects if n in BACK_DOORS]
        pixel_terrain = lambda px, py: self.terrain((px + 8) // 16, (py + 8) // 16)
        for r, w in self.routes:
            others = set().union(*[route_vertices(o, ow) for o, ow in self.routes if o is not r])
            for end, seg in ((r[0], r[:2]), (r[-1], r[-2:])):
                ex, ey = end
                if len(seg) == 2 and seg[0][1] == seg[1][1]:  # ends on a left-right run
                    cx, cy = ex * 16, (ey + (w - 1) / 2) * 16
                else:
                    cx, cy = (ex + (w - 1) / 2) * 16, ey * 16
                at_edge = ex <= 0 or ey <= 0 or ex >= self.cols or ey >= self.rows - 1
                on_route = end in others or any(a[0] <= ex <= a[2] and a[1] <= ey <= a[3]
                                                for a in getattr(self, "plazas", []))
                at_door = any(abs(cx - dx) <= 12 and abs(cy - dy) <= 12 for dx, dy, _ in ents + backs)
                if not (at_edge or on_route or at_door):
                    problems.append(f"path ends at vertex {end} with nowhere to go (no edge, door or other path)")
        for n, s, x, b in self.objects:
            for x0, x1, up, need in self.bases(n, s):
                gy = b - up
                for px in range(x + x0, x + x1 + 1, 3):
                    t = pixel_terrain(px, gy - 7)  # a base may sit up to 6 px onto a road edge
                    if need == "water" and not s.crop((x0, s.height - up - 1, x1 + 1, s.height - up)).getchannel("A").getbbox():
                        problems.append(f"{n} hangs over the water without touching it")
                        break
                    if need == "water":  # every column of the waterline row is on drawn water, not the bank
                        if not all(is_wet(q, gy - WATERLINE) for q in range(px, min(px + 3, x + x1 + 1))):
                            problems.append(f"{n}'s wet part is on the bank or {t} at ({px}, {gy})")
                            break
                        continue
                    if t in BLOCKED and n not in IN_WATER:
                        problems.append(f"{n} stands in {t} at ({px}, {gy})")
                        break
                    near_door = any(abs(px - dx) <= 20 and abs(gy - dy) <= 4 for dx, dy, dn in ents if dn == n)
                    in_plaza = any(a[0] * 16 <= px <= a[2] * 16 and a[1] * 16 <= gy <= a[3] * 16
                                   for a in getattr(self, "plazas", []))
                    if t == self.path and n not in WALKABLE | IN_WATER and not near_door and s.height > 24 \
                            and not in_plaza:
                        problems.append(f"{n} blocks the path at ({px}, {gy})")
                        break
        # things that float (a boat) are on the water all round, not half on the bank
        for n, s, x, b in self.objects:
            if n in AFLOAT:
                box = s.getchannel("A").getbbox()
                corners = [(x + box[0] + 1, b - s.height + box[1] + 1), (x + box[2] - 2, b - s.height + box[1] + 1),
                           (x + box[0] + 1, b - s.height + box[3] - 2), (x + box[2] - 2, b - s.height + box[3] - 2)]
                if not all(is_wet(*c) for c in corners):
                    problems.append(f"{n} at ({x}, {b}) isn't all on the water")
        boxes = [(n, x, b - min(s.height, 12), x + s.width, b) for n, s, x, b in self.objects
                 if n not in IN_WATER | WALKABLE]
        for i, p in enumerate(boxes):
            for q in boxes[i + 1:]:
                if p[1] < q[3] and q[1] < p[3] and p[2] < q[4] and q[2] < p[4]:
                    problems.append(f"{p[0]} at {p[1]} and {q[0]} at {q[1]} overlap at the base")
        return problems

    @staticmethod
    def bases(n, s):
        if n in BASES:
            return BASES[n]
        a = s.getchannel("A")
        cols = [i for i in range(s.width) if any(a.getpixel((i, s.height - 1 - k)) for k in range(2))]
        return [(cols[0], cols[-1], 0, "land")] if cols else []

    def fences(self, im, gates=()):
        """Hedge cells (tile coords) drawn from the auto-join sheet; gate cells join but aren't drawn."""
        sheet = T("hedge.png")
        joins = self.fence | set(gates) | self.gates
        for cx, cy in sorted(self.fence, key=lambda c: c[1]):
            i = sum(b for b, (dx, dy) in zip((1, 2, 4, 8), ((0, -1), (1, 0), (0, 1), (-1, 0)))
                    if (cx + dx, cy + dy) in joins)
            im.alpha_composite(sheet.crop((i % 4 * 16, i // 4 * 16, i % 4 * 16 + 16, i // 4 * 16 + 16)),
                               (cx * 16, cy * 16))

    def render(self, people=(), gates=()):
        im, problems = self.ground()
        problems += self.check(im)
        flat = [o for o in self.objects if o[0] in WALKABLE]
        for n, s, x, b in flat:
            im.alpha_composite(s, (x, b - s.height))
        self.fences(im, gates)
        stand = [o for o in self.objects if o not in flat] + \
                [(n, T(p), x - T(p).width // 2, y) for n, p, x, y in people]
        ground = im.copy()
        for n, s, x, b in sorted(stand, key=lambda o: o[3]):
            im.alpha_composite(s, (x, b - s.height))
            for x0, x1, up, need in self.bases(n, s) if n in BASES else []:
                if need == "water":  # the bottom rows go under: the water shows through, foam on top
                    y0 = b - up - WATERLINE
                    im.paste(ground.crop((x + x0, y0, x + x1 + 1, b - up)), (x + x0, y0))
                    foam = [NAMED["bone"] + (255,), NAMED["ice"] + (255,)]
                    for px in range(x + x0 - 1, x + x1 + 2):
                        im.putpixel((px, y0), foam[px % 2])
        return im, problems

def darken(im, lights, radius=56, unlit=lambda x, y: False):
    """Night in the palette: every pixel steps down its ramp, one step beyond `radius` of a light, two beyond
    twice that (dithered over a few pixels at each edge), so a lit place stays in the palette. Pixels where
    unlit(x, y) is true always take two steps (the tops of walls)."""
    down = {}
    for ramp in RAMPS.values():
        cols = [NAMED[n] for n, _ in ramp]
        for i, c in enumerate(cols):
            down[c] = [cols[max(0, i - k)] for k in range(3)]
    out = im.copy()
    for y in range(im.height):
        for x in range(im.width):
            p = im.getpixel((x, y))
            d = min(((x - lx) ** 2 + (y - ly) ** 2) ** 0.5 for lx, ly in lights) if lights else 1e9
            d += 3 if (x + y) % 2 else -3  # dither the edges of the light
            k = 2 if unlit(x, y) else 0 if d < radius else 1 if d < 2 * radius else 2
            if k and p[:3] in down:
                out.putpixel((x, y), down[p[:3]][k] + (255,))
    return out
