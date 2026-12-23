"""The maps laid out side by side as they lie in the world (levels.WORLD), with the country between them left dark and the ways over it
drawn as lines: docs/maps/world.png. Look at it after moving anything: a road, a river or a wall that doesn't carry on shows here."""
import os, re
from PIL import Image, ImageDraw
from common import MAP_IMAGES, ROOT
from palette import NAMED as P


def minutes():
    """How long each way takes, read from src/story.rs."""
    code = open(os.path.join(ROOT, "src", "story.rs")).read()
    body = code[code.index("pub fn minutes("):]
    body = body[:body.index("\n}")]
    return {door: int(m) for doors, m in re.findall(r'((?:"\w+"(?: \| )?)+) => (\d+)', body) for door in re.findall(r'"(\w+)"', doors)}


def draw(pictures):
    from levels import CELL, LEVELS, WORLD
    x0, y0 = min(x for x, _ in WORLD.values()), min(y for _, y in WORLD.values())
    x1 = max(WORLD[n][0] + pictures[n].width // CELL for n in WORLD)
    y1 = max(WORLD[n][1] + pictures[n].height // CELL for n in WORLD)
    im = Image.new("RGB", ((x1 - x0) * CELL, (y1 - y0) * CELL), P["pine"])
    d = ImageDraw.Draw(im)
    at = lambda n, x, y: ((WORLD[n][0] - x0) * CELL + x, (WORLD[n][1] - y0) * CELL + y)
    levels = {n: LEVELS[n]() for n in WORLD}
    for n in WORLD:
        for x, y, to, door in levels[n].exits:
            for q, w, back, other in levels[to].exits if to in WORLD else ():
                if other == door and back == n:
                    d.line((*at(n, x, y), *at(to, q, w)), fill=P["straw"], width=16)
    for a, xa, b, xb in (("foot", 5.5, "bank", 7.5), ("foot", 41.5, "yard", 19.5)):  # the river and the race
        d.line((*at(a, xa * CELL, levels[a].scene.h), *at(b, xb * CELL, 0)), fill=P["dusk"], width=48)
    for n in WORLD:
        im.paste(pictures[n].convert("RGB"), at(n, 0, 0))
    im.resize((im.width // 2, im.height // 2), Image.LANCZOS).save(os.path.join(MAP_IMAGES, "world.png"))
