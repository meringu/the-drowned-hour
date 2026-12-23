"""The game's 32-colour palette: every pixel in the game uses one of these colours."""

# (name, hex) in ramp order, dark to light.
RAMPS = {
    "ink":    [("ink", "14101a"), ("shadow", "2a2433"), ("slate", "4a4458"),
               ("stone", "7a7488"), ("ash", "b3adb8"), ("bone", "f2ede4")],
    "leaf":   [("pine", "1d3b2c"), ("moss", "2f5e34"), ("leaf", "4f8a3a"),
               ("grass", "86b443"), ("spring", "c6d867")],
    "wood":   [("bark", "3a2421"), ("oak", "63392a"), ("timber", "8f5a35"),
               ("straw", "bd8a4f"), ("sand", "e3c08a")],
    "ember":  [("wine", "5e1f2b"), ("brick", "a33139"), ("flame", "e0573d"),
               ("amber", "f39a4a"), ("gold", "f7d65a")],
    "skin":   [("skin", "f0b48c")],
    "sky":    [("night", "1b2550"), ("dusk", "2c4a8f"), ("sky", "3f7fc4"),
               ("ice", "6cc0e5"), ("mist", "b8ecf2")],
    "tech":   [("vat", "34a39a"), ("glow", "7af0c8")],
    "rot":    [("bruise", "3d2554"), ("violet", "6b3f8f"), ("orchid", "b06bc4")],
}

def hex_rgb(h):
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))

NAMED = {name: hex_rgb(h) for ramp in RAMPS.values() for name, h in ramp}
COLOURS = list(NAMED.values())
assert len(COLOURS) == 32, len(COLOURS)
