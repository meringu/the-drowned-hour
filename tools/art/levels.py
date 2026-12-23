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
BUILDINGS = {"inn", "post_office", "clock_tower", "police_station", "surgery", "row_house", "row_house_b", "mill", "cottage"}
# What each thing outdoors stands on or by. A name that isn't here is a problem: say where it belongs first.
ON_ROAD = {"bus", "handcart"}                                     # its wheels on a road, a square, or the verge right beside one
BY_ROAD = {"bus_stop_sign", "bench", "signpost", "lamp_post", "pump"}  # within three cells of one
LEANING = {"barrel", "crate", "water_butt", "sacks"}              # against a building, a hedge or a cart, never alone in a field
BY_WATER = {"reeds", "rowboat"}
BUILT_IN = {"dam_wall", "dam_steps", "steps_head", "gallery_door", "plot"}      # part of the ground


def foot(n, s, x, b):
    """The ground an object blocks, in level pixels (y down): a building's lower half, a tree's trunk, a prop's base."""
    if n in scene.IN_WATER and n not in FLAT:  # a boat on the water: the water blocks already
        return None
    if n in FLAT:
        return None
    base = Scene.bases(n, s)
    x0, x1 = (base[0][0], base[0][1]) if base else (s.getchannel("A").getbbox()[0], s.getchannel("A").getbbox()[2] - 1)
    if n in {"oak_tree", "pine_tree"}:
        mid = (x0 + x1) // 2
        x0, x1, depth = mid - 5, mid + 5, 6
    else:
        depth = FOOT_DEPTH.get(n, 8 if s.height <= 32 else s.height // 2)
        # as wide as the drawing is over those rows (a bed's legs are narrower than the bed)
        box = s.crop((0, s.height - depth, s.width, s.height)).getchannel("A").getbbox()
        if box:
            x0, x1 = box[0], box[2] - 1
    up = base[0][2] if base else 0  # the mill's walls end above its wheel
    return x + x0, b - max(depth, up + 8), x + x1 + 1, b - up


FLAT = {"rug", "window", "broken_window", "mat", "clocks", "dam_wall", "dam_steps", "steps_head", "gallery_door", "back_door", "rib", "work_light", "crack", "pigeonholes", "cell_door", "wall_clock", "plot"}
scene.WALKABLE |= FLAT  # flat things lie on the floor or hang on a wall: drawn into the ground
FOOT_DEPTH = {"bed": 24, "sickbed": 24, "bar": 14, "post_counter": 14, "desk": 14, "office_desk": 14, "doctor_desk": 14, "police_desk": 14,
              "workbench": 14, "telegraph": 12, "fireplace": 12, "dresser": 10, "bookshelf": 10, "medicine_cabinet": 10, "kegs": 12,
              "table": 14, "inn_table": 14, "clockwork": 14, "lever": 10, "stove": 12, "pipes": 10, "bus": 16, "winch": 16, "pump": 14, "signpost": 6, "bus_stop_sign": 6, "handcart": 14,
              "stairs_up": 4, "stepladder": 8}


class Level:
    """A playable map: a Scene for the ground and objects, plus people, exits and things to look at."""

    def __init__(self, scene, people, spawn, exits=(), things=(), extras=()):
        self.scene, self.people, self.spawn = scene, people, spawn
        self.arrivals = {}  # door -> where your feet land coming in by it, if not just off its spot
        self.zones = {}  # door -> (x0, y0, x1, y1), the ground that is the way out, if exit_zone() can't tell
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
            if LEANING & {n, m} and (BUILDINGS | LEANING | {"handcart"}) >= {n, m}:
                continue
            gap = max(c[0] - a[2], a[0] - c[2], c[1] - a[3], a[1] - c[3])
            need = 48 if n in BUILDINGS and m in BUILDINGS else getattr(s, "min_gap", 16)
            if gap < need:
                problems.append(f"{n} at {a[:2]} and {m} at {c[:2]} are {gap} px apart, need {need}")
    if s.base == "grass":
        problems += out_of_place(level)
    problems += covered(level) + unlit(level)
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


def out_of_place(level):
    """Things outdoors standing where such a thing wouldn't: a bus in the grass, a barrel alone in a field."""
    s, problems = level.scene, []
    road = lambda x, y: s.terrain(round(x / CELL), round(y / CELL)) == s.path
    water = lambda x, y: s.terrain(round(x / CELL), round(y / CELL)) in BLOCKED
    near = lambda test, x0, x1, y, far: any(test(x, y + dy) for x in range(int(x0) - far, int(x1) + far + 1, 4) for dy in range(-far, far + 1, 4))
    solid = [(n, foot(n, o, x, b)) for n, o, x, b in s.objects if n in BUILDINGS | LEANING | {"handcart"}]
    solid += [("hedge", (cx * CELL, cy * CELL, cx * CELL + CELL, cy * CELL + CELL)) for cx, cy in s.fence]
    for n, o, x, b in s.objects:
        x0, x1 = x + 4, x + o.width - 4
        ok = True
        if n in ON_ROAD:
            ok = all(near(road, q, q, b - 4, 8) for q in (x0, (x0 + x1) // 2, x1))
        elif n in BY_ROAD:
            ok = near(road, x0, x1, b, 48)
        elif n in LEANING:
            f = foot(n, o, x, b)
            ok = any(m != n and max(f[0] - g[2], g[0] - f[2], f[1] - g[3], g[1] - f[3]) <= 20 for m, g in solid)
        elif n in BY_WATER:
            ok = near(water, x0, x1, b, 24)
        elif n not in BUILDINGS | TREES | BUILT_IN:
            problems.append(f"{n}: say in levels.py what it stands on")
        if not ok:
            problems.append(f"{n} at ({x}, {b}) is out of place")
    return problems


ON_WALL = {"window", "broken_window", "window_broken", "wall_clock", "clocks", "back_door", "cell_door", "stairs_up", "key"}


def covered(level):
    """Things on a room's back wall with furniture standing in front of them."""
    if not isinstance(level.scene, Room):
        return []
    boxes = [(n, x, b - o.height, x + o.width, b) for n, o, x, b in level.scene.objects]
    boxes += [(n, x - T(p).width // 2, b - T(p).height, x + (T(p).width + 1) // 2, b) for n, p, x, b, _ in level.extras]
    return [f"{m} stands in front of {n}" for n, *a in boxes if n in ON_WALL for m, *c in boxes if m not in ON_WALL | {"mat", "note"}  # these lie on the floor at a door
            and min(a[2], c[2]) - max(a[0], c[0]) > 1 and min(a[3], c[3]) - max(a[1], c[1]) > 1]


def unlit(level):
    """Lights that come from nothing: each has to be in the picture of a lamp, a building with lit windows, or a lit thing."""
    lit = [(x, b - o.height, x + o.width, b) for n, o, x, b in level.scene.objects if n in BUILDINGS | {"lamp_post", "work_light", "bus"}]
    return [f"a light at ({x}, {y}) comes from nothing" for x, y, _ in getattr(level.scene, "lights", [])
            if not any(x0 <= x <= x1 and y0 <= y <= y1 + 16 for x0, y0, x1, y1 in lit)]


def exit_zone(level, x, y, door):
    """The ground that is the way out: the whole width of a road's end, a room's front gap, the step before a door."""
    s = level.scene
    if door in level.zones:
        return level.zones[door]
    if y > s.h - 24 and isinstance(s, Room):
        return (s.door[0], s.h - 12, s.door[1], s.h)
    for r, w in s.routes:
        half = w * CELL // 2 + 10
        for ex, ey in (r[0], r[-1]):
            if ex in (0, s.cols) and abs((ey + (w - 1) / 2) * CELL - y) <= 8 and abs(ex * CELL - x) < 24:
                return (0, y - half, 12, y + half) if ex == 0 else (s.w - 12, y - half, s.w, y + half)
            if ey in (0, s.rows) and abs((ex + (w - 1) / 2) * CELL - x) <= 8 and abs(ey * CELL - y) < 24:
                return (x - half, 0, x + half, 12) if ey == 0 else (x - half, s.h - 12, x + half, s.h)
    return (x - 9, y - 9, x + 9, y + 9)


FURTHEST, NEAREST = 14, 7  # cells walked in a minute, over the country between two maps


def world_problems(levels, minutes):
    """Whether the maps make one place when they are laid out side by side (WORLD): no map over another, every road, river and race
    going out of one side and coming in at the side facing it, far places further in minutes than near ones, doors on both sides
    of a wall facing each other."""
    problems = []
    rect = {n: (*WORLD[n], WORLD[n][0] + levels[n].scene.cols, WORLD[n][1] + levels[n].scene.rows) for n in WORLD}
    names = sorted(WORLD)
    for i, a in enumerate(names):
        for b in names[i + 1:]:
            (ax0, ay0, ax1, ay1), (bx0, by0, bx1, by1) = rect[a], rect[b]
            if ax0 < bx1 and bx0 < ax1 and ay0 < by1 and by0 < ay1:
                problems.append(f"{a} and {b} lie over each other")

    def side(n, x, y):
        s = levels[n].scene
        return "west" if x < 24 else "east" if x > s.w - 24 else "north" if y < 24 else "south" if y > s.h - 24 else None
    facing = {"west": "east", "east": "west", "north": "south", "south": "north"}

    def meets(what, a, pa, sa, b, pb):
        """A line leaving `a` on side `sa` at world point `pa` reaches `b` at `pb`: it may bend, but no more than the gap is long."""
        along, across = (0, 1) if sa in ("east", "west") else (1, 0)
        gap = (pb[along] - pa[along]) * (1 if sa in ("east", "south") else -1)
        if gap < -1:
            problems.append(f"{what}: leaves {a} going {sa}, but {b} is the other way")
        elif abs(pb[across] - pa[across]) > gap + 1:
            problems.append(f"{what}: {a} and {b} don't line up ({pa} to {pb})")
    at = lambda n, x, y: (WORLD[n][0] + x / CELL, WORLD[n][1] + y / CELL)
    for a in names:
        for x, y, b, door in levels[a].exits:
            if b not in WORLD:
                continue
            back = [(q, w) for q, w, to, d in levels[b].exits if d == door and to == a]
            if not back:
                problems.append(f"{door}: no way back from {b} to {a}")
                continue
            sa, sb = side(a, x, y), side(b, *back[0])
            if door == "steps":  # up the face of the wall: straight above
                sa, sb = ("north", "south") if a == "foot" else ("south", "north")
            elif door == "allotments" and a == "square":
                sa = "north"
            elif door == "allotments":
                sb = "north"
            if sa is None or sb != facing[sa]:
                problems.append(f"{door}: leaves {a} going {sa} and comes into {b} from the {sb}")
                continue
            meets(door, a, at(a, x, y), sa, b, at(b, *back[0]))
            if minutes[door] > 1 and door != "steps":
                middle = lambda n: ((rect[n][0] + rect[n][2]) / 2, (rect[n][1] + rect[n][3]) / 2)
                speed = math.dist(middle(a), middle(b)) / minutes[door]
                if not NEAREST <= speed <= FURTHEST:
                    problems.append(f"{door}: {speed:.0f} cells a minute, the other ways take {NEAREST} to {FURTHEST}")
    # water: where it leaves the foot of the dam it comes into the next map down
    for upper, lower, columns in (("foot", "bank", (4, 7)), ("foot", "yard", (40, 43))):
        s, t = levels[upper].scene, levels[lower].scene
        wet = [x for x in range(t.cols + 1) if t.terrain(x, 0) in BLOCKED]
        meets(f"the water from {upper}", upper, (WORLD[upper][0] + sum(columns) / 2, WORLD[upper][1] + s.rows), "south",
              lower, (WORLD[lower][0] + (wet[0] + wet[-1]) / 2, WORLD[lower][1]))
    # a hedge that reaches the edge of a map carries on over it
    for a in names:
        for b in names:
            if rect[a][2] == rect[b][0]:
                ends = [{WORLD[n][1] + y for x, y in levels[n].scene.fence if x == col} for n, col in ((a, levels[a].scene.cols - 1), (b, 0))]
                shared = range(max(rect[a][1], rect[b][1]), min(rect[a][3], rect[b][3]))
                problems += [f"{a} and {b}: a hedge stops at the edge between them, at row {y}" for y in (ends[0] ^ ends[1]) & set(shared)]
    # a road that runs off a map leads somewhere
    for n, level in levels.items():
        s = level.scene
        for r, w in s.routes:
            for ex, ey in (r[0], r[-1]):
                if ex in (0, s.cols) or ey in (0, s.rows):
                    px, py = (ex * CELL, (ey + (w - 1) / 2) * CELL) if ex in (0, s.cols) else ((ex + (w - 1) / 2) * CELL, ey * CELL)
                    here = at(n, px, py)
                    on = any(math.dist(here, at(m, x, y)) < 1.6 for m in WORLD for x, y, _, _ in levels[m].exits)
                    if not on:
                        problems.append(f"{n}: the road at ({ex}, {ey}) runs off the map and leads nowhere")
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


# ---------------------------------------------------------------------------------------------- rooms

WALL_TOP, WALL_FACE = 8, 40  # the back wall: a dark top edge, then its face
BACK = WALL_TOP + WALL_FACE  # 48: where the floor starts
FLOORS = {  # base, seam, highlight
    "planks": ("timber", "oak", "straw"), "flagstone": ("stone", "slate", "ash"),
    "cellar": ("slate", "shadow", "stone")}
WALLS = {  # face, shade, light, top
    "logs": ("timber", "oak", "straw", "bark"), "plaster": ("bone", "ash", "bone", "bark"),
    "stone": ("stone", "slate", "ash", "shadow"),
    "cellar": ("slate", "shadow", "stone", "ink")}


class Room(Scene):
    """A room behind a door: a back wall, side walls, a floor and a gap in the front wall to leave by."""

    def __init__(self, cols, rows, floor, wall, inner=False):
        assert cols % 2 == 0, "an even room, so that the gap in its front wall is two whole cells"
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


def outdoors(cols, rows, paved=None):
    s = Scene("grass", cols=cols, rows=rows, w=cols * CELL, h=rows * CELL)
    s.paved = paved  # where the streets are cobbled, as a test of a pixel; the country's roads are earth
    s.min_gap, s.plazas, s.dark, s.lights = 16, [], True, []
    return s


def lit(s, name, *spots):
    """Lit windows: small lights at spots measured from a building's bottom-left corner."""
    x, b = next((x, b) for n, _, x, b in s.objects if n == name)
    s.lights += [(x + dx, b - dy, r) for dx, dy, r in spots]


# ---------------------------------------------------------------------------------------------- the town


# Where each map lies in the world, in cells from the square's top-left corner, x east and y south. world_problems() checks that
# the maps agree with it, and world.py draws it (docs/maps/world.png).
WORLD = {"square": (0, 0), "lane": (-38, 1), "bank": (3, -34), "foot": (5, -66), "top": (5, -84), "yard": (54, -14)}


def square():
    """The square, west to east along the north side of the street: the police station with its back yard, the post office, the bank
    walk going north, the inn, the clock. A hedge runs behind them all. The gap in it, by the water butt, leads over the allotments.
    The bus stands in the square, by its stop."""
    s = outdoors(46, 26, paved=lambda x, y: y >= 90 or x < 112)
    st = 13
    s.routes = [([(0, st), (46, st)], 2), ([(4, 10), (4, st)], 1), ([(12, 10), (12, st)], 1), ([(24, 10), (24, st)], 1),
                ([(32, 10), (32, st)], 1), ([(18, 0), (18, st)], 2), ([(0, 4), (4, 4), (4, 5)], 1)]
    s.plazas = [(20, 11, 38, 18)]
    s.areas = [("dirt", lambda x, y: 20 <= x <= 38 and 12 <= y <= 18 or x == 40 and y <= 5)]
    s.put("police_station", "town/police_station.png", 8, 160)
    s.put("post_office", "town/post_office.png", 166, 160)
    s.put("inn", "town/inn.png", 320, 160)
    s.put("clock_tower", "town/clock_tower.png", 488, 160)
    s.put("bus", "town/bus.png", 408, 256)
    s.put("bus_stop_sign", "town/bus_stop.png", 424, 287)
    s.put("bench", "town/bench.png", 456, 286)
    s.put("pump", "town/pump.png", 356, 262)
    s.put("signpost", "town/signpost.png", 256, 260)
    s.put("water_butt", "town/water_butt.png", 650, 112)
    s.put("handcart", "town/handcart.png", 531, 256)
    s.put("barrel", "barrel.png", 449, 158)
    s.put("crate", "crate.png", 148, 158)
    for x, b in ((572, 40), (572, 64), (672, 40), (672, 64)):
        s.put("plot", "town/plot.png", x, b)
    gaps = {17, 18, 39, 40}
    s.fence = {(x, 2) for x in range(0, 8)} | {(7, y) for y in range(2, 9)} | {(0, 8)} | {(x, 5) for x in range(7, 46) if x not in gaps}
    lamps(s, [(140, 262), (30, 262), (322, 286), (598, 286), (552, 196), (700, 262)])
    lit(s, "inn", (64, 14, 26), (24, 16, 16), (104, 16, 16), (64, 46, 14)), lit(s, "post_office", (62, 16, 24))
    lit(s, "bus", (56, 34, 40), (20, 30, 24), (92, 30, 28)), lit(s, "clock_tower", (24, 70, 16))
    lit(s, "police_station", (26, 16, 14), (86, 16, 14), (56, 38, 16))
    people = [who("wren", "wren", 372, 298), who("stranger", "stranger", 508, 290, "west"), who("dobbs_square", "dobbs", 634, 282),
              who("stranger_square", "stranger", 120, 218, "east")]
    exits = [(x, y, n, n) for x, y, n in [(*door_of(s, "inn"), "inn"), (*door_of(s, "post_office"), "post"),
                                          (*door_of(s, "clock_tower"), "tower"), (*door_of(s, "police_station"), "police")]]
    exits += [(6, st * 16 + 8, "lane", "lane"), (46 * 16 - 6, st * 16 + 8, "yard", "mill_road"), (18 * 16 + 8, 6, "bank", "bank_walk"),
              (640, 88, "foot", "allotments")]
    things = [("signpost", 280, 264), ("bus_stop", 432, 292), ("water_butt", 666, 116), ("handcart", 552, 268),
              ("bus", 470, 264), ("pump", 372, 266)]
    _woods(s, people, lambda x, y: x < 9 and y < 9 or 35 <= x and y < 6, clear=(0, 5, 45, 20), seed=5)
    level = Level(s, people, spawn=(548, 284), exits=exits, things=things, extras=[("ladder", "town/ladder.png", 338, 288, False)])
    level.arrivals = {"allotments": (640, 118)}
    level.zones = {"allotments": (624, 70, 656, 96)}
    s.walls = [(624, 0, 656, 72)]  # the path beyond the gap is on the way to the dam already
    level.staged = {"stranger_square"}
    return level


def lane():
    """Church Lane: Tamblin's house, the surgery and Mrs Sedge's on the north side, and a path to the back yard of the police
    station, which stands on the square just past the lane's east end."""
    s = outdoors(38, 22, paved=lambda x, y: True)
    st = 12
    s.routes = [([(6, st), (38, st)], 2), ([(6, 9), (6, st)], 1), ([(17, 9), (17, st)], 1), ([(27, 9), (27, st)], 1),
                ([(33, st), (33, 3), (38, 3)], 1)]
    s.put("row_house", "town/row_house.png", 69, 144)
    s.put("surgery", "town/surgery.png", 216, 144)
    s.put("row_house_b", "town/row_house_b.png", 380, 144)
    s.put("bench", "town/bench.png", 176, 256)
    s.put("barrel", "barrel.png", 151, 142)
    lamps(s, [(190, 182), (350, 182), (480, 246), (60, 246), (330, 246), (548, 110)])
    lit(s, "surgery", (56, 72, 20))
    s.fence = {(x, 7) for x in range(35, 38)} | {(x, 1) for x in range(31, 38)}  # carried on from the station's yard
    people = [who("wren_lane", "wren", 368, 252)]
    exits = [(38 * 16 - 6, st * 16 + 8, "square", "lane"), (*door_of(s, "surgery"), "surgery", "surgery"), (38 * 16 - 6, 48, "police", "police_back")]
    things = [("tamblin_house", 124, 150), ("sedge_house", 410, 150)]
    _woods(s, people, lambda x, y: False, clear=(1, 4, 37, 17), seed=11)
    level = Level(s, people, spawn=(560, 212), exits=exits, things=things, extras=[("ladder", "town/ladder.png", 344, 250, False)])
    return level


# ---------------------------------------------------------------------------------------------- the river, the race and the dam

RACE = (18, 21)  # the mill race's vertex columns at the mill


def yard():
    """The mill: its wheel in the race, the office behind the lit window, and the race gate upstream. The race and the path along it
    come down from the dam."""
    s = outdoors(30, 26)
    w0, w1 = RACE
    s.areas = [("water", lambda x, y: w0 <= x <= w1)]
    s.stream = (w0 * CELL + 6, w1 * CELL - 6)
    s.routes = [([(0, 20), (10, 20)], 2), ([(10, 0), (10, 20)], 2), ([(10, 13), (14, 13)], 1), ([(14, 12), (14, 13)], 1)]
    s.put("mill", "town/mill.png", 190, 203)
    s.put("sacks", "town/sacks.png", 92, 300)
    s.put("handcart", "town/handcart.png", 28, 314)
    for rx, rb in ((258, 330), (258, 380), (354, 160), (354, 300)):
        s.put("reeds", "reeds.png", rx, rb)
    lamps(s, [(208, 262), (130, 150), (134, 262), (206, 90)])
    lit(s, "mill", (67, 28, 24))
    dx, dy = door_of(s, "mill")
    exits = [(6, 20 * 16 + 8, "square", "mill_road"), (10 * 16 + 8, 6, "foot", "race"), (dx, dy, "office", "office")]
    things = [("office_window", 257, 206), ("race_gate", 272, 92), ("wheel", 276, 214)]
    _woods(s, [], lambda x, y: w0 - 2 <= x <= w1 + 2, clear=(2, 4, 23, 22), seed=17)
    return Level(s, [], spawn=(40, 20 * 16 + 8), exits=exits, things=things,
                 extras=[("race_gate", "town/race_gate.png", 312, 88, False), ("race_gate_down", "town/race_gate_down.png", 312, 88, False)])


def bank():
    """The bank walk: up along the river from the town to the dam, with the bench Mrs Sedge sits on. The river turns away west above
    the town."""
    s = outdoors(28, 26)
    s.areas = [("water", lambda x, y: 6 <= x <= 9 and y <= 21 or x <= 9 and 18 <= y <= 21)]
    s.stream, s.stream_end = (6 * CELL + 6, 9 * CELL - 6), 18 * CELL
    s.routes = [([(15, 0), (15, 26)], 2)]
    s.put("bench", "town/bench.png", 160, 150)
    s.put("rowboat", "town/rowboat.png", 24, 328)
    for rx, rb in ((160, 60), (160, 210), (160, 330), (68, 120)):
        s.put("reeds", "reeds.png", rx, rb)
    lamps(s, [(204, 100), (280, 200), (204, 300), (280, 380)])
    people = [who("sedge", "sedge", 204, 150), who("dobbs_bank", "dobbs", 248, 110)]
    exits = [(15 * 16 + 8, 26 * 16 - 6, "square", "bank_walk"), (15 * 16 + 8, 6, "foot", "bank_foot")]
    _woods(s, people, lambda x, y: x < 11 and y < 23, clear=(5, 1, 20, 25), seed=23)
    level = Level(s, people, spawn=(248, 370), exits=exits, things=[("rowboat", 84, 356)])
    level.staged, level.together = {"dobbs_bank"}, {"sedge", "bench"}
    return level


def foot_of_dam():
    """The foot of the dam: the wall across the whole north side, the iron steps up it, the gallery's door and the keeper's cottage.
    The overflow comes down the west end into the river. The sluice lets out at the east end, into the mill race."""
    s = outdoors(46, 24)
    s.areas = [("water", lambda x, y: (4 <= x <= 7 or 40 <= x <= 43) and y >= 7)]
    s.stream = (4 * CELL + 6, 7 * CELL - 6)
    s.routes = [([(13, 14), (36, 14)], 2), ([(13, 14), (13, 24)], 2), ([(36, 14), (36, 24)], 2), ([(26, 14), (26, 24)], 1),
                ([(18, 9), (18, 14)], 2), ([(28, 9), (28, 14)], 1), ([(30, 20), (30, 21), (36, 21)], 1)]
    s.plazas = [(17, 8, 30, 10)]
    s.areas.append(("dirt", lambda x, y: 17 <= x <= 30 and 8 <= y <= 10))
    s.put("dam_wall", "town/dam_wall.png", 0, 128)
    s.put("dam_steps", "town/dam_steps.png", STEPS[0] - 8, 128)
    s.put("gallery_door", "town/gallery_door.png", 28 * 16 - 16, 128)
    s.walls = [(0, 0, 46 * CELL, 128)]
    s.put("cottage", "town/cottage.png", 451, 314)
    s.put("crate", "crate.png", 564, 312)
    s.put("water_butt", "town/water_butt.png", 531, 312)
    for x, b in ((336, 356), (336, 380), (440, 384)):
        s.put("plot", "town/plot.png", x, b)
    lamps(s, [(248, 176), (490, 176), (170, 280), (610, 300), (388, 220)])
    lit(s, "cottage", (53, 16, 22))
    dx, dy = door_of(s, "cottage")
    exits = [(13 * 16 + 8, 24 * 16 - 6, "bank", "bank_foot"), (36 * 16 + 8, 24 * 16 - 6, "yard", "race"), (26 * 16, 24 * 16 - 6, "square", "allotments"),
             (sum(STEPS) // 2, 132, "top", "steps"), (28 * 16, 132, "gallery", "gallery"), (dx, dy, "cottage", "cottage")]
    _woods(s, [], lambda x, y: x < 9 or 38 <= x <= 45 or y < 11, clear=(4, 0, 44, 20), seed=29)
    level = Level(s, [], spawn=(216, 340), exits=exits, things=[("wall", 380, 136)])
    level.arrivals = {"steps": (sum(STEPS) // 2, 156), "gallery": (28 * 16, 156)}
    return level


STEPS = (18 * 16, 20 * 16)  # the iron steps' left and right edge, on both maps of the dam: whole cells


class DamTop(Scene):
    """The walk along the top of the dam: the reservoir almost level with it on one side, a long way down on the other."""

    def __init__(self):
        super().__init__("floor", cols=46, rows=18, w=46 * CELL, h=18 * CELL)
        self.min_gap, self.dark = 16, True
        x0, x1 = STEPS
        # over the rail only at the head of the steps, and no further down them than the exit
        self.walls = [(0, 0, self.w, 7 * CELL), (0, 13 * CELL, x0, self.h), (x1, 13 * CELL, self.w, self.h), (0, 14 * CELL, self.w, self.h)]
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
        x0, x1 = STEPS  # the head of the steps: a gap in the rail
        d.rectangle((x0, 13 * CELL - 14, x1, 13 * CELL + 5), fill=P["slate"])
        return im, []


def top():
    s = DamTop()
    x0, x1 = STEPS
    s.put("steps_head", T("town/dam_steps.png").crop((0, 0, 48, 80)), x0 - 8, s.h)
    s.put("winch", "town/winch.png", 41 * 16 + 8 - 24, 150)  # over the sluice, where the race begins
    s.put("crate", "crate.png", 440, 140)
    for x, b in ((60, 134), (220, 134), (400, 134), (560, 134), (714, 134), (x1 + 12, 13 * CELL - 14)):  # the last by the steps
        s.put("lamp_post", "lamp_post.png", x, b)
        s.lights.append((x + 7, b - 26, 72 if b == 134 else 52))
    people = [who("fenn", "fenn", 616, 168)]
    mid = (x0 + x1) // 2
    level = Level(s, people, spawn=(mid, 180), exits=[(mid, 13 * CELL + 8, "foot", "steps")],
                  things=[("winch", 664, 156), ("gauge", 520, 124)], extras=[("winch_handle", "town/winch_handle.png", 664, 134, False)])
    s.put("gauge", "town/gauge.png", 512, 126)
    level.arrivals = {"steps": (mid, 13 * CELL - 14)}
    level.zones = {"steps": (x0, 13 * CELL, x1, 14 * CELL)}
    return level


# ---------------------------------------------------------------------------------------------- behind the doors


def inn():
    r = Room(18, 11, "planks", "plaster")
    furniture(r, [("rooms/window_night", 130, 40), ("rooms/stairs_up", 254, 66), ("rooms/kegs", 48, 64), ("fireplace", 192, 62),
                  ("rooms/bar", 64, 104), ("rooms/inn_table", 176, 122), ("rooms/inn_table", 240, 150)])
    people = [who("nell", "nell", 120, 96), who("driver", "driver", 208, 122, "west"), who("crake_inn", "crake", 208, 154, "east"),
              who("ivy_inn", "ivy", 72, 146)]
    level = Level(r, people, spawn=(144, 142), exits=[room_exit(r, "square", "inn")], things=[("fireplace", 192, 66)])
    level.together = {"driver", "crake_inn", "inn_table", "ivy_inn"}
    return level


def post():
    r = Room(16, 10, "planks", "plaster")
    furniture(r, [("rooms/window_night", 86, 40), ("rooms/pigeonholes", 48, 64), ("rooms/telegraph", 131, 66),
                  ("rooms/post_counter", 60, 112), ("rooms/waste_basket", 184, 68)])
    return Level(r, [who("ivy", "ivy", 88, 80)], spawn=(128, 130), exits=[room_exit(r, "square", "post")],
                 things=[("telegraph", 128, 72), ("basket", 184, 72), ("tray", 72, 114)])


def police():
    r = Room(16, 10, "flagstone", "stone")
    furniture(r, [("rooms/window_night", 40, 40), ("rooms/back_door", 208, 50), ("rooms/cell_door", 136, 48), ("rooms/police_desk", 56, 88),
                  ("rooms/mat", 208, 72)])
    level = Level(r, [who("dobbs", "dobbs", 107, 92)], spawn=(128, 130),
                  exits=[room_exit(r, "square", "police"), (208, 54, "lane", "police_back")],
                  things=[("note", 204, 72), ("prints", 176, 96), ("cell", 136, 52), ("police_desk", 56, 92)],
                  extras=[("prints", "rooms/prints.png", 180, 104, False), ("note", "rooms/note.png", 206, 80, False)])
    return level


def tower():
    r = Room(16, 11, "planks", "stone")
    furniture(r, [("rooms/clocks", 42, 40), ("rooms/clockwork", 138, 74), ("rooms/workbench_ledger", 208, 72), ("rooms/stepladder", 86, 79),
                  ("crate", 40, 72)])
    people = [who("tamblin_ladder", "tamblin", 84, 84, "north"), who("tamblin", "tamblin", 176, 106)]
    level = Level(r, people, spawn=(128, 146), exits=[room_exit(r, "square", "tower")],
                  things=[("ledger", 208, 78), ("clockwork", 138, 80)])
    level.raised = {"tamblin_ladder": 22}
    level.staged, level.together = {"tamblin_ladder"}, {"tamblin_ladder", "stepladder", "clockwork", "crate"}
    return level


def surgery():
    r = Room(18, 11, "planks", "plaster")
    furniture(r, [("rooms/window_night", 250, 40), ("rooms/wall_clock", 65, 40), ("rooms/medicine_cabinet", 40, 68), ("rooms/doctor_desk", 104, 84), ("rooms/stairs_up", 216, 66),
                  ("rug", 144, 126), ("rooms/bookshelf", 165, 60), ("rooms/armchair", 48, 134)])
    return Level(r, [who("doctor", "doctor", 172, 96)], spawn=(144, 146),
                 exits=[room_exit(r, "lane", "surgery"), (216, 70, "bedroom", "stairs")],
                 things=[("desk", 104, 90), ("umbrella_stand", 236, 144), ("coat", 252, 106), ("cabinet", 40, 74)],
                 extras=[("stand", "rooms/umbrella_stand.png", 236, 148, True), ("stand_empty", "rooms/umbrella_stand_empty.png", 236, 148, True),
                         ("coat", "rooms/coat_wet.png", 252, 104, True)])


def bedroom():
    r = Room(12, 10, "planks", "plaster", inner=True)
    furniture(r, [("rooms/window_night", 114, 40), ("rooms/night_table", 88, 76), ("rug", 100, 124), ("rooms/dresser", 160, 62)])
    return Level(r, [], spawn=(96, 130), exits=[room_exit(r, "surgery", "stairs")], things=[("book", 88, 80), ("bedroom_window", 114, 54)],
                 extras=[("pearl_asleep", "rooms/sickbed.png", 48, 98, True), ("pearl", "rooms/sickbed_awake.png", 48, 98, True)])


def office():
    r = Room(16, 10, "planks", "logs")
    furniture(r, [("rooms/window_night", 48, 40), ("rooms/office_desk", 100, 96), ("rug", 128, 134),
                  ("town/sacks", 44, 138), ("rooms/bookshelf", 100, 60)])
    return Level(r, [who("crake", "crake", 156, 92)], spawn=(128, 130), exits=[room_exit(r, "yard", "office")],
                 things=[("safe", 200, 84), ("crake_desk", 100, 102)],
                 extras=[("window_broken", "rooms/window_broken.png", 48, 40, False), ("safe", "rooms/safe.png", 200, 78, True), ("safe_open", "rooms/safe_open.png", 200, 78, True)])


def cottage():
    r = Room(12, 9, "planks", "logs")
    furniture(r, [("rooms/window_night", 56, 40), ("rooms/stove", 100, 66), ("rooms/bed", 40, 100), ("rooms/table", 152, 118)])
    return Level(r, [who("fenn_cottage", "fenn", 80, 94)], spawn=(96, 118), exits=[room_exit(r, "foot", "cottage")],
                 things=[("key", 148, 58), ("stove", 100, 70)], extras=[("key", "rooms/key_hook.png", 148, 46, False)])


def gallery():
    """The tunnel through the inside of the dam."""
    r = Room(28, 9, "cellar", "cellar")
    r.dark, r.lights = True, [(224, 60, 66), (72, 60, 60), (376, 60, 66)]
    for x, _, _ in r.lights:
        r.place("work_light", "rooms/work_light.png", x, 44)
    for x in range(40, 440, 32):  # the crack is at the ninth
        r.place("rib", "rooms/rib.png", x, 50)
    furniture(r, [("rooms/crack", 304, 46), ("rooms/lever", 400, 78), ("rooms/pipes", 136, 66)])
    return Level(r, [who("doctor_gallery", "doctor", 356, 100, "west")], spawn=(224, 116), exits=[room_exit(r, "foot", "gallery")],
                 things=[("crack", 304, 60), ("lever", 400, 84)])


LEVELS = {"square": square, "lane": lane, "inn": inn, "post": post, "police": police, "tower": tower, "surgery": surgery, "bedroom": bedroom,
          "yard": yard, "office": office, "bank": bank, "foot": foot_of_dam, "cottage": cottage, "gallery": gallery, "top": top}
