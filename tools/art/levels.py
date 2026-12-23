"""The game's maps: the town square and Church Lane, the way up to the dam, the mill, and the rooms behind the doors.
maps.py exports them.

layout_problems() checks every map (docs/art.md, "Maps"):
- people stand off the roads, at least a tile clear of any path, so a road is never blocked;
- every road tile is walkable, so walking along a road follows it;
- things that block walking keep a gap you fit through (one free cell), buildings three cells apart;
- every door, person and thing to look at can be reached from where you start."""
import math, random
from PIL import Image, ImageDraw
import scene
from scene import Scene, route_vertices, BLOCKED, ENTRANCES
from common import T
from palette import NAMED as P

TREES = {"oak_tree", "pine_tree", "bush"}
CELL = 16
BUILDINGS = {"inn", "post_office", "clock_tower", "police_station", "surgery", "row_house", "row_house_b", "mill", "gauge_hut"}


def foot(n, s, x, b):
    """The ground an object blocks, in level pixels (y down): a building's lower half, a tree's trunk, a prop's base."""
    if n in scene.IN_WATER and n not in FLAT:  # a boat on the water: the water blocks already
        return None
    if n in FLAT or n == "support":
        return None
    base = Scene.bases(n, s)
    x0, x1 = (base[0][0], base[0][1]) if base else (s.getchannel("A").getbbox()[0], s.getchannel("A").getbbox()[2] - 1)
    if n in {"oak_tree", "pine_tree"}:
        mid = (x0 + x1) // 2
        x0, x1, depth = mid - 5, mid + 5, 6
    elif n in FLAT or n == "support":  # a support frame is walked through, under its beam
        return None
    else:
        depth = FOOT_DEPTH.get(n, 8 if s.height <= 32 else s.height // 2)
        # as wide as the drawing is over those rows (a bed's legs are narrower than the bed)
        box = s.crop((0, s.height - depth, s.width, s.height)).getchannel("A").getbbox()
        if box:
            x0, x1 = box[0], box[2] - 1
    return x + x0, b - depth, x + x1 + 1, b


FLAT = {"rug", "window", "broken_window", "mat", "clocks", "dam_wall", "dam_steps", "gallery_door", "back_door", "rib", "work_light", "crack", "pigeonholes", "cell_door"}
scene.WALKABLE |= FLAT  # flat things lie on the floor or hang on a wall: drawn into the ground
FOOT_DEPTH = {"bed": 24, "sickbed": 24, "bar": 14, "post_counter": 14, "desk": 14, "office_desk": 14, "doctor_desk": 14, "police_desk": 14,
              "workbench": 14, "telegraph": 12, "fireplace": 12, "dresser": 10, "bookshelf": 10, "medicine_cabinet": 10, "kegs": 12,
              "table": 14, "inn_table": 14, "clockwork": 14, "lever": 10, "stove": 12, "pipes": 10, "bus": 20, "winch": 16, "race_gate": 0,
              "stairs_up": 4, "stepladder": 8}


class Level:
    """A playable map: a Scene for the ground and objects, plus people, exits and things to look at."""

    def __init__(self, scene, people, spawn, exits=(), things=(), extras=()):
        self.scene, self.people, self.spawn = scene, people, spawn
        self.raised = {}  # who is off the floor (up a ladder), and how far
        self.extras = list(extras)  # (name, sprite, x, y, blocks): things that come and go as the story says
        self.exits = list(exits)    # (x, y, to, door name) spots that lead to another map
        self.things = list(things)  # (name, x, y) spots to tap and look at

    def blocked_grid(self, feet=True):
        """The game's walking grid, worked out the way src/map does: True where nothing may walk. Without `feet`,
        only the ground's own blocks (water, walls): the game adds objects and people itself."""
        s = self.scene
        cols, rows = s.w // CELL, s.h // CELL
        grid = [[False] * cols for _ in range(rows)]

        def block(x0, y0, x1, y1):
            for cy in range(max(0, int(y0 // CELL)), min(rows, int(math.ceil(y1 / CELL)))):
                for cx in range(max(0, int(x0 // CELL)), min(cols, int(math.ceil(x1 / CELL)))):
                    grid[cy][cx] = True
        for n, spr, x, b in s.objects if feet else []:
            f = foot(n, spr, x, b)
            if f:
                block(*f)
        for _, _, x, y in self.people if feet else []:
            block(x - 5, y - 9, x + 5, y + 1)
        for _, p, x, y, blocks in self.extras if feet else []:
            if blocks:
                half = T(p).width * 0.36
                block(x - half, y - 10, x + half, y)
        for cy in range(rows):
            for cx in range(cols):
                solid = BLOCKED | getattr(s, "solid", set())
                wet = sum(s.terrain(cx + i, cy + j) in solid for i in (0, 1) for j in (0, 1))
                if wet >= 2:
                    grid[cy][cx] = True
        for x0, y0, x1, y1 in getattr(s, "walls", []):
            block(x0, y0, x1, y1)
        # decks over water (the wharf) are walked on
        for x0, y0, x1, y1 in getattr(s, "decks", []):
            for cy in range(y0 // CELL, y1 // CELL):
                for cx in range(x0 // CELL, x1 // CELL):
                    grid[cy][cx] = False
        return grid


def reachable(grid, start):
    rows, cols = len(grid), len(grid[0])
    seen, todo = {start}, [start]
    while todo:
        cx, cy = todo.pop()
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            c = (cx + dx, cy + dy)
            if 0 <= c[0] < cols and 0 <= c[1] < rows and not grid[c[1]][c[0]] and c not in seen:
                seen.add(c)
                todo.append(c)
    return seen


def layout_problems(level):
    s, problems = level.scene, []
    grid = level.blocked_grid()
    rows, cols = len(grid), len(grid[0])
    free = lambda c: 0 <= c[0] < cols and 0 <= c[1] < rows and not grid[c[1]][c[0]]
    # the cells beside each road vertex (a vertex is the corner where four cells meet)
    lanes = []
    for r, w in s.routes:
        verts = route_vertices(r, w)
        ends = {r[0], r[-1]}
        lanes.append((verts, ends))
    lane_cells = {(x + i, y + j) for verts, _ in lanes for x, y in verts for i in (-1, 0) for j in (-1, 0)}
    # people stand off the roads, a cell clear
    staged = getattr(level, "staged", set())  # people only there for a scene, on the trail on purpose
    for n, _, x, y in level.people:
        if n in staged:
            continue
        cx, cy = x // CELL, (y - 4) // CELL
        near = {(cx + i, cy + j) for i in (-1, 0, 1) for j in (-1, 0, 1)}
        if near & lane_cells:
            problems.append(f"{n} stands on or next to a road at ({x}, {y})")
    # a road is walkable all along: at every vertex but its ends, at least two of the four cells round it are free
    for verts, ends in lanes:
        for x, y in sorted(verts):
            if min(abs(x - ex) + abs(y - ey) for ex, ey in ends) <= 1 or not (0 < x < cols and 0 < y < rows):
                continue
            if sum(free((x + i, y + j)) for i in (-1, 0) for j in (-1, 0)) < 2:
                problems.append(f"the road is blocked at vertex ({x}, {y})")
    # room to walk between things
    feet = []
    for n, spr, x, b in s.objects:
        f = foot(n, spr, x, b)
        if f and n not in TREES:
            feet.append((n, f))
    feet += [(n, (x - 5, y - 9, x + 5, y + 1)) for n, _, x, y in level.people]
    same = lambda n: n.split("_")[0]  # one person's two spots are never both taken
    together = getattr(level, "together", set())
    for i, (n, a) in enumerate(feet):
        for m, c in feet[i + 1:]:
            if same(n) == same(m) and n not in BUILDINGS or (n in together and m in together):
                continue
            gap = max(c[0] - a[2], a[0] - c[2], c[1] - a[3], a[1] - c[3])
            need = 48 if n in BUILDINGS and m in BUILDINGS else getattr(s, "min_gap", 16)
            if gap < need:
                problems.append(f"{n} at {a[:2]} and {m} at {c[:2]} are {gap} px apart, need {need}")
    # everything can be reached
    start = (int(level.spawn[0]) // CELL, int(level.spawn[1] - 4) // CELL)
    if not free(start):
        problems.append(f"you start on a blocked cell {start}")
    seen = reachable(grid, start)
    near = lambda x, y: {((x + dx) // CELL, (y + dy) // CELL) for dx in (-16, 0, 16) for dy in (-16, 0, 16)}
    targets = [(f"door of {n}", x, y + 8) for x, y, n in s.entrances()] + \
              [(f"exit to {to}", x, y) for x, y, to, _ in level.exits] + \
              [(n, x, y) for n, _, x, y in level.people] + [(n, x, y) for n, x, y in level.things]
    for what, x, y in targets:
        if not near(x, y) & seen:
            problems.append(f"{what} at ({x}, {y}) can't be reached")
    return problems


def _woods(s, people, pond, clear=(3, 8, 57, 33), seed=7, kinds=("oak_tree", "oak_tree", "pine_tree", "bush"), tries=4000):
    """Trees thicken towards the map's edge; the town and its roads stay clear. `clear` is the rectangle of tiles
    kept free of trees, besides the roads' own margins; `pond(x, y)` is true on tiles to keep clear too."""
    rng = random.Random(seed)
    sprites = {n: f"{n}.png" for n in kinds}
    clear = [clear]
    road = {v for r, w in s.routes for v in route_vertices(r, w)}
    road |= {(x, y) for a in s.plazas for x in range(a[0], a[2] + 1) for y in range(a[1], a[3] + 1)}
    road |= s.fence | s.gates
    taken = [(x, b - min(o.height, 12), x + o.width, b) for _, o, x, b in s.objects]
    taken += [(x - 12, y - 12, x + 12, y + 4) for _, _, x, y in people]
    low = [(x, b - o.height, x + o.width, b) for n, o, x, b in s.objects if o.height <= 24]
    for _ in range(tries):
        n = rng.choice(kinds)
        spr = T(sprites[n])
        x, b = rng.randrange(-8, s.w - spr.width + 8), rng.randrange(spr.height // 2, s.h + 12)
        tx, ty = (x + spr.width // 2) // CELL, b // CELL
        gap = max(clear[0][0] - tx, tx - clear[0][2], clear[0][1] - ty, ty - clear[0][3], 0)
        if rng.random() > min(gap / 5, 1) * 0.85 + 0.03:
            continue
        cells = {((x + dx) // 16 + i, (b + dy) // 16 + j) for dx in (0, spr.width) for dy in (-24, 0)
                 for i in (-1, 0, 1) for j in (0, 1)}
        if cells & road or any(pond(*c) for c in cells):
            continue
        box = (x - 4, b - min(spr.height, 12) - 4, x + spr.width + 4, b + 4)
        if any(box[0] < t[2] and t[0] < box[2] and box[1] < t[3] and t[1] < box[3] for t in taken):
            continue
        # nothing small is half hidden by a tree in front of it, as if it sat in the branches
        if any(x < t[2] and t[0] < x + spr.width and b - spr.height < t[3] and t[1] < b for t in low):
            continue
        s.put(n, sprites[n], x, b)
        if spr.height <= 24:
            low.append((x, b - spr.height, x + spr.width, b))
        taken.append((x, b - min(spr.height, 12), x + spr.width, b))


# ---------------------------------------------------------------------------------------------- the Fields

FIELDS_COLS, FIELDS_ROWS = 60, 36
ROAD = 18  # the road's top vertex row: the same row as the town's street, so the two meet


# ---------------------------------------------------------------------------------------------- rooms

WALL_TOP, WALL_FACE = 8, 40  # the back wall: a dark top edge, then its face
BACK = WALL_TOP + WALL_FACE  # 48: where the floor starts
FLOORS = {  # base, seam, highlight
    "planks": ("timber", "oak", "straw"), "flagstone": ("stone", "slate", "ash"), "earth": ("straw", "timber", "sand"),
    "cellar": ("slate", "shadow", "stone")}
WALLS = {  # face, shade, light, top
    "logs": ("timber", "oak", "straw", "bark"), "plaster": ("bone", "ash", "bone", "bark"),
    "stone": ("stone", "slate", "ash", "shadow"), "hide": ("sand", "straw", "bone", "oak"),
    "cellar": ("slate", "shadow", "stone", "ink")}


class Room(Scene):
    """A room behind a door: a back wall, side walls, a floor and a gap in the front wall to leave by."""

    def __init__(self, cols, rows, floor, wall, inner=False):
        super().__init__("floor", cols=cols, rows=rows, w=cols * CELL, h=rows * CELL)
        self.floor, self.wall, self.min_gap = floor, wall, 16
        mid = cols * CELL // 2
        self.door, self.inner = (mid - 16, mid + 16), inner  # an inner door has more floor behind it, not the street
        W, H = self.w, self.h
        self.walls = [(0, 0, W, BACK), (0, 0, CELL, H), (W - CELL, 0, W, H)]
        self.walls += [(0, H - CELL, self.door[0], H), (self.door[1], H - CELL, W, H)]

    def ground(self):
        W, H = self.w, self.h
        im = Image.new("RGBA", (W, H), P["ink"] + (255,))
        d = ImageDraw.Draw(im)
        base, seam, hi = (P[c] for c in FLOORS[self.floor])
        d.rectangle((0, BACK, W - 1, H - 1), fill=base)
        rng = random.Random(self.cols * 31 + self.rows)
        if self.floor == "planks":  # boards 6 px tall, seams staggered
            for y in range(BACK, H, 6):
                d.line((0, y, W, y), fill=seam)
                d.line((0, y + 1, W, y + 1), fill=hi) if rng.random() < 0.0 else None
                x = rng.randrange(0, 48)
                while x < W:
                    d.line((x, y, x, y + 5), fill=seam)
                    x += rng.randrange(40, 72)
        elif self.floor in ("flagstone", "cellar"):  # slabs 16 x 12, offset each row
            for i, y in enumerate(range(BACK, H, 12)):
                d.line((0, y, W, y), fill=seam)
                for x in range((i % 2) * 8, W, 16):
                    d.line((x, y, x, y + 11), fill=seam)
                    if rng.random() < 0.35:
                        d.point((x + 2, y + 2), fill=hi)
        else:  # beaten earth: a few regular specks
            for y in range(BACK + 3, H, 7):
                for x in range((y * 5) % 11, W, 13):
                    d.point((x, y), fill=hi if (x + y) % 3 else seam)
        # the back wall
        face, shade, light, top = (P[c] for c in WALLS[self.wall])
        d.rectangle((0, WALL_TOP, W - 1, BACK - 1), fill=face)
        if self.wall == "logs":
            for y in range(WALL_TOP, BACK, 8):
                d.line((0, y, W, y), fill=light)
                d.line((0, y + 6, W, y + 7), fill=shade)
        elif self.wall == "plaster":
            d.rectangle((0, BACK - 6, W, BACK - 1), fill=P["timber"])
            d.line((0, BACK - 6, W, BACK - 6), fill=P["straw"])
            for x in range(40, W - 16, 64):
                d.rectangle((x, WALL_TOP, x + 5, BACK - 1), fill=P["timber"])
                d.line((x, WALL_TOP, x, BACK - 1), fill=P["straw"])
        elif self.wall in ("stone", "cellar"):
            for i, y in enumerate(range(WALL_TOP, BACK, 8)):
                d.line((0, y, W, y), fill=shade)
                for x in range((i % 2) * 12, W, 24):
                    d.line((x, y, x, y + 7), fill=shade)
                    d.point((x + 1, y + 1), fill=light)
        else:  # hide stretched on poles
            for x in range(24, W, 32):
                d.rectangle((x, WALL_TOP, x + 2, BACK - 1), fill=P["oak"])
            for y in range(WALL_TOP + 6, BACK, 10):
                d.line((0, y, W, y), fill=shade)
        d.rectangle((0, 0, W - 1, WALL_TOP - 1), fill=top)
        d.line((0, BACK, W, BACK), fill=P["shadow"])  # the wall's foot shadow on the floor
        d.line((0, BACK + 1, W, BACK + 1), fill=seam)
        # side and front walls: the tops of walls, seen from above
        for x0, y0, x1, y1 in self.walls[1:]:
            d.rectangle((x0, max(y0, 0), x1 - 1, y1 - 1), fill=top)
        d.line((CELL - 1, WALL_TOP, CELL - 1, H - CELL), fill=shade)
        d.line((W - CELL, WALL_TOP, W - CELL, H - CELL), fill=shade)
        self.doorway(d, base, hi)
        return im, []

    def doorway(self, d, base, hi):
        """The way out: a wooden frame
        through the wall, a stone sill, the path and grass outside in the dark, and a woven mat."""
        W, H = self.w, self.h
        x0, x1 = self.door
        top = H - CELL
        # outside: the path out, with grass either side
        d.rectangle((x0, top, x1 - 1, H - 1), fill=P["moss"])
        d.rectangle((x0 + 7, top, x1 - 8, H - 1), fill=P["oak"])
        for y in range(top + 2, H, 3):
            d.point((x0 + 9 + (y * 7) % 13, y), fill=P["timber"])
            d.point((x0 + 2 + (y * 3) % 4, y), fill=P["pine"])
            d.point((x1 - 3 - (y * 5) % 4, y), fill=P["pine"])
        if self.inner:
            d.rectangle((x0, top, x1 - 1, H - 1), fill=P[FLOORS[self.floor][1]])
        # the frame: posts at the sides, dark where they meet the wall
        for x in (x0, x1 - 3):
            d.rectangle((x, top - 2, x + 2, H - 1), fill=P["timber"])
            d.line((x + 1, top - 2, x + 1, H - 1), fill=P["straw"])
        d.line((x0 - 1, top - 2, x0 - 1, H - 1), fill=P["bark"])
        d.line((x1, top - 2, x1, H - 1), fill=P["bark"])
        # the sill
        d.rectangle((x0 + 3, top, x1 - 4, top + 1), fill=P["stone"])
        d.line((x0 + 3, top, x1 - 4, top), fill=P["ash"])
        # a woven mat, fringed at the ends
        mx0, mx1, my0, my1 = x0 + 5, x1 - 6, top - 8, top - 3
        d.rectangle((mx0, my0, mx1, my1), fill=P["brick"])
        d.rectangle((mx0, my0, mx1, my1), outline=P["wine"])
        for x in range(mx0 + 2, mx1 - 1, 4):
            d.line((x, my0 + 2, x, my1 - 2), fill=P["flame"])
        d.line((mx0 + 2, (my0 + my1) // 2, mx1 - 2, (my0 + my1) // 2), fill=P["amber"])
        for x in range(mx0 + 1, mx1, 2):
            d.point((x, my0 - 1), fill=P["sand"])
            d.point((x, my1 + 1), fill=P["sand"])

    def place(self, name, sprite, cx, bottom):
        im = T(sprite)
        self.put(name, sprite, cx - im.width // 2, bottom)


def room_exit(room, to, door):
    """The front-wall gap: walking into it leads back out."""
    return (room.w // 2, room.h - 8, to, door)


def furniture(room, items):
    for n, cx, b in items:
        sprite = f"{n}.png"
        name = {"window_night": "window", "window_broken": "broken_window"}.get(n.split("/")[-1], n.split("/")[-1])
        room.place(name, sprite, cx, b)


P_TOWN = "town/characters/"


def who(name, picture, x, y, d="south"):
    return (name, f"{P_TOWN}{picture}_{d}.png", x, y)


def door_of(s, name):
    return next((x, y) for x, y, n in s.entrances() if n == name)


def lamps(s, spots):
    """Lamp posts, each with its light."""
    for x, b in spots:
        s.put("lamp_post", "lamp_post.png", x, b)
        s.lights.append((x + 7, b - 26, 60))


def outdoors(cols, rows):
    s = Scene("grass", cols=cols, rows=rows, w=cols * CELL, h=rows * CELL)
    s.min_gap, s.plazas, s.dark, s.lights = 16, [], True, []
    return s


def lit(s, name, *spots):
    """Lit windows: small lights at spots measured from a building's bottom-left corner."""
    x, b = next((x, b) for n, _, x, b in s.objects if n == name)
    s.lights += [(x + dx, b - dy, r) for dx, dy, r in spots]


# ---------------------------------------------------------------------------------------------- the town


def square():
    """The square: the post office, the inn, the clock and the police station along the north side of the street, the bus stop on
    the south side. The street runs west into Church Lane and east to the mill; the bank walk goes north, and behind the
    water butt a gap in the hedge leads over the allotments."""
    s = outdoors(46, 26)
    st = 13
    s.routes = [([(0, st), (46, st)], 2),
                ([(8, 10), (8, st)], 1), ([(17, 10), (17, st)], 1), ([(25, 10), (25, st)], 1), ([(33, 10), (33, st)], 1),
                ([(39, 0), (39, st)], 2)]
    s.plazas = [(14, 11, 30, 18)]
    s.areas = [("dirt", lambda x, y: 14 <= x <= 30 and 12 <= y <= 18)]
    s.put("post_office", "town/post_office.png", 8 * 16 - 24, 160)
    s.put("inn", "inn.png", 17 * 16 - 40, 160)
    s.put("clock_tower", "town/clock_tower.png", 25 * 16 - 24, 160)
    s.put("police_station", "town/police_station.png", 33 * 16 - 38, 160)
    s.put("bus", "town/bus.png", 380, 316)
    s.put("bench", "town/bench.png", 304, 286)
    s.put("well", "well.png", 384, 252)
    s.put("signpost", "signpost.png", 664, 204)
    s.put("water_butt", "town/water_butt.png", 60, 118)
    s.put("handcart", "town/handcart.png", 560, 288)
    s.put("barrel", "barrel.png", 212, 156)
    s.put("crate", "crate.png", 588, 156)
    s.fence = {(x, 5) for x in range(4, 37)}
    lamps(s, [(200, 200), (352, 196), (468, 260), (224, 304), (600, 204), (350, 350), (96, 260), (696, 264)])
    lit(s, "inn", (40, 14, 22), (16, 30, 14), (64, 30, 14)), lit(s, "post_office", (44, 14, 18)), lit(s, "clock_tower", (23, 40, 16))
    lit(s, "police_station", (38, 22, 18))
    people = [who("wren", "wren", 260, 300), who("stranger", "stranger", 328, 316, "west"), who("dobbs_square", "dobbs", 492, 292),
              who("stranger_square", "stranger", 248, 208, "east")]
    exits = [(x, y, n, n) for x, y, n in [(*door_of(s, "inn"), "inn"), (*door_of(s, "post_office"), "post"),
                                          (*door_of(s, "clock_tower"), "tower"), (*door_of(s, "police_station"), "police")]]
    exits += [(4, st * 16 + 8, "lane", "lane"), (46 * 16 - 4, st * 16 + 8, "yard", "mill_road"), (39 * 16 + 8, 6, "bank", "bank_walk"),
              (36, 86, "foot", "allotments")]
    things = [("signpost", 672, 206), ("bus_stop", 320, 288), ("water_butt", 76, 120), ("handcart", 592, 290),
              ("bus", 420, 318), ("well", 400, 254)]
    _woods(s, people, lambda x, y: x < 6 and y < 9, clear=(3, 6, 43, 21), seed=5)
    level = Level(s, people, spawn=(336, 280), exits=exits, things=things)
    level.arrivals = {"allotments": (36, 112)}
    level.staged = {"stranger_square"}
    return level


def lane():
    """Church Lane: Tamblin's house, the surgery and Mrs Sedge's on the north side, and a path round the back of the police
    station."""
    s = outdoors(38, 22)
    st = 12
    s.routes = [([(0, st), (38, st)], 2), ([(8, 9), (8, st)], 1), ([(18, 9), (18, st)], 1), ([(28, 9), (28, st)], 1),
                ([(31, st), (31, 22)], 1)]
    s.put("row_house", "town/row_house.png", 8 * 16 - 17, 144)
    s.put("surgery", "town/surgery.png", 18 * 16 - 40, 144)
    s.put("row_house_b", "town/row_house_b.png", 28 * 16 - 24, 144)
    s.put("bench", "town/bench.png", 176, 260)
    s.put("barrel", "barrel.png", 172, 140)
    lamps(s, [(208, 184), (352, 184), (528, 184), (72, 256), (400, 256)])
    lit(s, "surgery", (40, 58, 18), (54, 14, 14))
    people = [who("wren_lane", "wren", 300, 264)]
    exits = [(38 * 16 - 4, st * 16 + 8, "square", "lane"), (*door_of(s, "surgery"), "surgery", "surgery"), (31 * 16, 22 * 16 - 6, "police", "police_back")]
    things = [("tamblin_house", 128, 150), ("sedge_house", 448, 150)]
    _woods(s, people, lambda x, y: False, clear=(4, 5, 36, 17), seed=11)
    return Level(s, people, spawn=(560, 212), exits=exits, things=things)


# ---------------------------------------------------------------------------------------------- the river and the dam

RIVER = (30, 33)  # the river's vertex columns, at the mill and below the dam


def yard():
    """The mill: its wheel in the river, the office behind the wheel house's door, and the race gate up the bank."""
    s = outdoors(40, 26)
    r, (w0, w1) = 14, RIVER
    s.areas = [("water", lambda x, y: w0 <= x <= w1)]
    s.stream = (w0 * CELL + 6, w1 * CELL - 6)
    s.routes = [([(0, 17), (22, 17)], 2), ([(22, 0), (22, 17)], 2), ([(22, 13), (28, 13)], 1), ([(28, 12), (28, 13)], 1)]
    x, b = (w0 - 4) * CELL, 12 * CELL + 5
    s.put("mill", "mill.png", x, b)
    s.put("race_gate", "town/race_gate.png", w0 * CELL, 88)
    s.put("sacks", "sacks.png", 260, 208)
    s.put("handcart", "town/handcart.png", 184, 236)
    s.put("crate", "crate.png", 288, 176)
    s.put("barrel", "barrel.png", 424, 300)
    for rx, rb in ((452, 300), (452, 370), (548, 160), (548, 300)):
        s.put("reeds", "reeds.png", rx, rb)
    lamps(s, [(400, 256), (320, 160), (120, 260), (392, 104)])
    lit(s, "mill", (37, 60, 16), (37, 14, 20))
    dx, dy = door_of(s, "mill")
    exits = [(4, 17 * 16 + 8, "square", "mill_road"), (22 * 16 + 8, 6, "foot", "race"), (dx, dy, "office", "office")]
    things = [("office_window", 432, 206), ("race_gate", 470, 92), ("wheel", 476, 214)]
    _woods(s, [], lambda x, y: w0 - 2 <= x <= w1 + 2, clear=(4, 5, 33, 20), seed=17)
    return Level(s, [], spawn=(40, 17 * 16 + 8), exits=exits, things=things)


def bank():
    """The bank walk: along the river, with the bench Mrs Sedge sits on."""
    s = outdoors(44, 20)
    s.areas = [("water", lambda x, y: 2 <= y <= 5)]
    s.routes = [([(0, 10), (44, 10)], 2)]
    s.put("bench", "town/bench.png", 316, 134)
    s.put("rowboat", "rowboat.png", 520, 76)
    for rx, rb in ((90, 100), (200, 104), (420, 102), (610, 100)):
        s.put("reeds", "reeds.png", rx, rb)
    lamps(s, [(288, 150), (96, 224), (520, 224), (640, 150)])
    people = [who("sedge", "sedge", 364, 130), who("dobbs_bank", "dobbs", 600, 176, "west")]
    exits = [(4, 168, "square", "bank_walk"), (44 * 16 - 4, 168, "foot", "bank_foot")]
    _woods(s, people, lambda x, y: y < 7, clear=(1, 7, 43, 15), seed=23)
    level = Level(s, people, spawn=(40, 168), exits=exits, things=[("rowboat", 536, 112)])
    level.staged = {"dobbs_bank"}
    return level


def foot_of_dam():
    """The foot of the dam: the wall across the whole north side, the iron steps up it, the gallery's door, the keeper's
    cottage, and the river coming out below the overflow."""
    s = outdoors(35, 24)
    w0, w1 = RIVER
    s.areas = [("water", lambda x, y: w0 <= x <= w1 and y >= 7)]
    s.stream = (w0 * CELL + 6, w1 * CELL - 6)
    s.routes = [([(0, 14), (24, 14)], 2), ([(6, 14), (6, 24)], 2), ([(24, 14), (24, 24)], 2), ([(9, 9), (9, 14)], 2), ([(18, 9), (18, 14)], 1)]
    s.plazas = [(8, 8, 20, 10)]
    s.areas.append(("dirt", lambda x, y: 8 <= x <= 20 and 8 <= y <= 10))
    s.put("dam_wall", "town/dam_wall.png", 0, 128)
    s.put("dam_steps", "town/dam_steps.png", 9 * 16 - 16, 128)
    s.put("gallery_door", "town/gallery_door.png", 18 * 16 - 16, 128)
    s.walls = [(0, 0, 35 * CELL, 128)]
    s.put("gauge_hut", "town/gauge_hut.png", 14 * 16 - 24, 312)
    s.routes.append(([(14, 20), (14, 21), (24, 21)], 1))
    s.put("crate", "crate.png", 272, 304)
    s.put("water_butt", "town/water_butt.png", 164, 308)
    lamps(s, [(120, 176), (328, 176), (168, 268), (352, 300)])
    s.lights += [(18 * 16, 108, 26)]
    lit(s, "gauge_hut", (24, 26, 18))
    dx, dy = door_of(s, "gauge_hut")
    exits = [(7 * 16, 24 * 16 - 6, "bank", "bank_foot"), (25 * 16, 24 * 16 - 6, "yard", "race"), (4, 14 * 16 + 8, "square", "allotments"),
             (9 * 16 + 8, 132, "top", "steps"), (18 * 16, 132, "gallery", "gallery"), (dx, dy, "cottage", "cottage")]
    _woods(s, [], lambda x, y: x > w0 - 2 or y < 11, clear=(4, 0, 34, 20), seed=29)
    level = Level(s, [], spawn=(112, 340), exits=exits, things=[("wall", 380, 136)])
    level.arrivals = {"steps": (9 * 16 + 8, 154), "gallery": (18 * 16, 154)}
    return level


class DamTop(Scene):
    """The walk along the top of the dam: the reservoir almost level with it on one side, a long way down on the other."""

    def __init__(self):
        super().__init__("floor", cols=44, rows=18, w=44 * CELL, h=18 * CELL)
        self.min_gap, self.dark = 16, True
        self.walls = [(0, 0, self.w, 7 * CELL), (0, 13 * CELL, self.w, self.h)]
        self.lights = []

    def ground(self):
        W, H = self.w, self.h
        im = Image.new("RGBA", (W, H), P["ink"] + (255,))
        d = ImageDraw.Draw(im)
        d.rectangle((0, 0, W, 6 * CELL), fill=P["dusk"])
        rng = random.Random(3)
        for _ in range(420):  # rain-pocked water, up to the wall
            x, y = rng.randrange(W), rng.randrange(6 * CELL)
            d.line((x, y, x + rng.randrange(2, 9), y), fill=P[rng.choice(("sky", "sky", "night", "ice"))])
        d.rectangle((0, 6 * CELL - 3, W, 6 * CELL - 1), fill=P["sky"])
        d.rectangle((0, 6 * CELL, W, 7 * CELL), fill=P["stone"])  # the parapet on the water side
        d.line((0, 6 * CELL, W, 6 * CELL), fill=P["ash"])
        d.line((0, 7 * CELL, W, 7 * CELL), fill=P["shadow"])
        d.rectangle((0, 7 * CELL + 1, W, 13 * CELL), fill=P["slate"])
        for i, y in enumerate(range(7 * CELL + 1, 13 * CELL, 12)):  # slabs
            d.line((0, y, W, y), fill=P["shadow"])
            for x in range((i % 2) * 16, W, 32):
                d.line((x, y, x, y + 11), fill=P["shadow"])
                if rng.random() < 0.3:
                    d.line((x + 6, y + 6, x + 6 + rng.randrange(4, 12), y + 6), fill=P["dusk"])  # puddles
        d.rectangle((0, 13 * CELL, W, 13 * CELL + 5), fill=P["stone"])
        d.line((0, 13 * CELL, W, 13 * CELL), fill=P["ash"])
        for y in (13 * CELL - 12, 13 * CELL - 6):  # the rail over the drop
            d.line((0, y, W, y), fill=P["ash"])
        for x in range(8, W, 24):
            d.line((x, 13 * CELL - 13, x, 13 * CELL + 2), fill=P["bone"])
        for y in range(13 * CELL + 6, H):  # the wall going down into the dark
            for x in range(W):
                if (x + y) % 2 == 0 and y < 13 * CELL + 22:
                    d.point((x, y), fill=P["shadow"])
        # the head of the steps: a gap in the rail
        d.rectangle((40, 13 * CELL - 14, 72, 13 * CELL + 5), fill=P["slate"])
        for y in range(13 * CELL, H, 6):
            d.rectangle((40, y, 72, y + 3), fill=P["ash"])
        return im, []


def top():
    s = DamTop()
    s.walls = [(0, 0, s.w, 7 * CELL), (0, 13 * CELL, 32, s.h), (80, 13 * CELL, s.w, s.h)]
    s.put("winch", "town/winch.png", 380, 150)
    s.put("crate", "crate.png", 250, 140)
    for x in (120, 300, 480, 640):
        s.put("lamp_post", "lamp_post.png", x, 134)
        s.lights.append((x + 7, 108, 72))
    people = [who("fenn", "fenn", 340, 168)]
    level = Level(s, people, spawn=(56, 190), exits=[(56, 13 * CELL + 10, "foot", "steps")],
                  things=[("winch", 412, 156), ("gauge", 540, 124)])
    s.put("gauge", "town/gauge.png", 532, 126)
    level.arrivals = {"steps": (56, 13 * CELL - 12)}
    return level


# ---------------------------------------------------------------------------------------------- behind the doors


def inn():
    r = Room(18, 11, "planks", "plaster")
    furniture(r, [("rooms/window_night", 168, 40), ("rooms/window_night", 248, 40), ("kegs", 48, 64), ("fireplace", 208, 62),
                  ("bar", 64, 104), ("inn_table", 176, 122), ("inn_table", 240, 150)])
    people = [who("nell", "nell", 120, 96), who("driver", "driver", 208, 122, "west"), who("crake_inn", "crake", 208, 154, "east"),
              who("ivy_inn", "ivy", 72, 146)]
    level = Level(r, people, spawn=(144, 142), exits=[room_exit(r, "square", "inn")], things=[("fireplace", 208, 66)])
    level.together = {"driver", "crake_inn", "inn_table", "ivy_inn"}
    return level


def post():
    r = Room(16, 10, "planks", "plaster")
    furniture(r, [("rooms/window_night", 216, 40), ("rooms/pigeonholes", 48, 64), ("rooms/telegraph", 128, 66),
                  ("rooms/post_counter", 60, 112), ("rooms/waste_basket", 180, 68)])
    return Level(r, [who("ivy", "ivy", 88, 80)], spawn=(128, 130), exits=[room_exit(r, "square", "post")],
                 things=[("telegraph", 128, 72), ("basket", 180, 72), ("tray", 72, 114)])


def police():
    r = Room(16, 10, "flagstone", "stone")
    furniture(r, [("rooms/window_night", 40, 40), ("rooms/back_door", 208, 50), ("rooms/cell_door", 136, 48), ("rooms/police_desk", 56, 88),
                  ("rooms/mat", 208, 72)])
    level = Level(r, [who("dobbs", "dobbs", 104, 92)], spawn=(128, 130),
                  exits=[room_exit(r, "square", "police"), (208, 54, "lane", "police_back")],
                  things=[("note", 204, 72), ("prints", 176, 96), ("cell", 136, 52), ("police_desk", 56, 92)],
                  extras=[("prints", "rooms/prints.png", 180, 104, False), ("note", "rooms/note.png", 206, 80, False)])
    return level


def tower():
    r = Room(16, 11, "planks", "stone")
    furniture(r, [("rooms/clocks", 48, 40), ("rooms/clockwork", 128, 74), ("rooms/workbench_ledger", 208, 72), ("rooms/stepladder", 80, 79),
                  ("crate", 40, 72)])
    people = [who("tamblin_ladder", "tamblin", 78, 84, "north"), who("tamblin", "tamblin", 176, 106)]
    level = Level(r, people, spawn=(128, 146), exits=[room_exit(r, "square", "tower")],
                  things=[("ledger", 208, 78), ("clockwork", 128, 80)])
    level.raised = {"tamblin_ladder": 22}
    level.staged, level.together = {"tamblin_ladder"}, {"tamblin_ladder", "stepladder", "clockwork", "crate"}
    return level


def surgery():
    r = Room(17, 11, "planks", "plaster")
    furniture(r, [("rooms/window_night", 88, 40), ("rooms/medicine_cabinet", 40, 68), ("rooms/doctor_desk", 104, 78), ("rooms/stairs_up", 216, 66),
                  ("rug", 136, 126), ("bookshelf", 160, 60), ("rooms/armchair", 48, 134)])
    return Level(r, [who("doctor", "doctor", 172, 96)], spawn=(136, 146),
                 exits=[room_exit(r, "lane", "surgery"), (216, 70, "bedroom", "stairs")],
                 things=[("desk", 104, 84), ("umbrella_stand", 236, 144), ("coat", 248, 106), ("cabinet", 40, 74)],
                 extras=[("stand", "rooms/umbrella_stand.png", 236, 148, True), ("stand_empty", "rooms/umbrella_stand_empty.png", 236, 148, True),
                         ("coat", "rooms/coat_wet.png", 240, 104, True)])


def bedroom():
    r = Room(12, 10, "planks", "plaster", inner=True)
    furniture(r, [("rooms/window_night", 136, 40), ("rooms/night_table", 88, 76), ("rug", 100, 124), ("dresser", 164, 62)])
    return Level(r, [], spawn=(96, 130), exits=[room_exit(r, "surgery", "stairs")], things=[("book", 88, 80), ("bedroom_window", 136, 54)],
                 extras=[("pearl_asleep", "rooms/sickbed.png", 48, 98, True), ("pearl", "rooms/sickbed_awake.png", 48, 98, True)])


def office():
    r = Room(16, 10, "planks", "logs")
    furniture(r, [("rooms/window_night", 48, 40), ("rooms/window_night", 200, 40), ("rooms/office_desk", 100, 96), ("rug", 128, 134),
                  ("sacks", 44, 138), ("bookshelf", 100, 60)])
    return Level(r, [who("crake", "crake", 156, 92)], spawn=(128, 130), exits=[room_exit(r, "yard", "office")],
                 things=[("safe", 200, 84), ("crake_desk", 100, 102)],
                 extras=[("safe", "rooms/safe.png", 200, 78, True), ("safe_open", "rooms/safe_open.png", 200, 78, True)])


def cottage():
    r = Room(12, 9, "planks", "logs")
    furniture(r, [("rooms/window_night", 56, 40), ("rooms/stove", 100, 66), ("bed", 40, 100), ("table", 152, 118)])
    return Level(r, [who("fenn_cottage", "fenn", 80, 94)], spawn=(96, 118), exits=[room_exit(r, "foot", "cottage")],
                 things=[("key", 148, 58), ("stove", 100, 70)], extras=[("key", "rooms/key_hook.png", 148, 46, False)])


def gallery():
    """The tunnel through the inside of the dam."""
    r = Room(28, 9, "cellar", "cellar")
    r.dark, r.lights = True, [(224, 60, 66), (72, 60, 60), (376, 60, 66)]
    for x, _, _ in r.lights:
        r.place("work_light", "rooms/work_light.png", x, 44)
    for x in range(40, 440, 48):
        r.place("rib", "rooms/rib.png", x, 50)
    furniture(r, [("rooms/crack", 304, 46), ("rooms/lever", 400, 78), ("rooms/pipes", 136, 66)])
    return Level(r, [who("doctor_gallery", "doctor", 356, 100, "west")], spawn=(224, 116), exits=[room_exit(r, "foot", "gallery")],
                 things=[("crack", 304, 60), ("lever", 400, 84)])


LEVELS = {"square": square, "lane": lane, "inn": inn, "post": post, "police": police, "tower": tower, "surgery": surgery, "bedroom": bedroom,
          "yard": yard, "office": office, "bank": bank, "foot": foot_of_dam, "cottage": cottage, "gallery": gallery, "top": top}
