"""Plain ground is mostly plain, with an odd tuft. Every *_variants.png strip is stored plainest first; a cell uses tile 0
most of the time and one of the detailed tiles now and then."""
from collections import Counter

PLAIN_SHARE = 0.85


def detail(tile):
    """How many pixels differ from the tile's most common colour."""
    px = list(tile.convert("RGBA").getdata())
    return len(px) - Counter(px).most_common(1)[0][1]


def plain_first(strip):
    """Reorder a strip of 16 px tiles so the plainest comes first (stable for ties)."""
    from PIL import Image
    tiles = [strip.crop((i * 16, 0, i * 16 + 16, 16)) for i in range(strip.width // 16)]
    out = Image.new("RGBA", strip.size)
    for i, t in enumerate(sorted(tiles, key=detail)):
        out.alpha_composite(t.convert("RGBA"), (i * 16, 0))
    return out


def cell_hash(x, y):
    """A fixed number for a cell, so the same cell always gets the same tile."""
    h = (x * 374761393 + y * 668265263) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    return h ^ (h >> 16)


def pick(tiles, x, y):
    """The tile for a plain cell at grid (x, y)."""
    h = cell_hash(x, y)
    if (h % 1000) < PLAIN_SHARE * 1000 or len(tiles) == 1:
        return tiles[0]
    return tiles[1 + (h // 1000) % (len(tiles) - 1)]
