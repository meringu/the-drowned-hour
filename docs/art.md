# Art

Chunky hand-placed pixels and flat colour, at night, in the rain. Every pixel comes from one fixed palette and every sprite follows the
same size rules.

## Palette

32 colours in 8 ramps (`tools/art/palette.py`; `src/ui.rs` has the interface's). Interface and text use them too.

- **Night is made by stepping colours along their ramp**, never by tinting.
- **Light means something.** Every lamp and lit window lights the ground round it, and a lit window means that somebody is up.
- **Outlines.** People and anything you can tap have a 1 px `ink` outline. Terrain and buildings use the darkest colour of their own ramp.
- No anti-aliasing, no noise.

## Sizes

| Thing | Size |
|---|---|
| Grid, ground tiles | 16 px |
| People | 32×32 picture, about 26 px tall, feet on the bottom row, 8 directions |
| Doors | Taller than the people who use them |
| Trees | About 32×48 |
| Text | The game's own font (`tools/art/font.py`): capitals 7 px tall |

Everything is drawn at the same density and shown at the same scale: nothing is resized, rotated or blended on screen.

## The pipeline

```
python3 tools/art/make.py     # under a minute; needs only Python and Pillow
```

It makes every file in `assets/textures` and `assets/maps`, the same every time, from the sources in `art/`, and then checks them. To
change a picture, change what draws it and run it again: an edit to a file in `assets/` is lost.

| Script | What it makes |
|---|---|
| `build.py` | Raw PixelLab pictures snapped to the palette, trimmed, cleaned of drawn-in ground |
| `walks.py` | Your walk and Wren's, one sheet each |
| `font.py` | The font, drawn glyph by glyph |
| `title.py` | The title's backdrop and logo, the page's icons |
| `maps.py`, from `levels.py` | Every map: its ground, its JSON for the game, its sheet of dark, and an overview in `docs/maps` |
| `scenes.py` | The full-screen pictures |
| `qc.py` | The checks: pin holes, scale, lines cut off from their sprite, a map with something blocked or unreachable |

`art/shared` holds pictures the game has in common with Beyond the Wyrmwood. `art/pixellab` holds the raw pictures, with the
request for each beside it (`spec.json`, `characters.json`). New ones come from [PixelLab](https://www.pixellab.ai) with `batch.py`
and `characters.py`, which skip what is already there. They need a token in `PIXELLAB_TOKEN`. `make.py` never asks PixelLab for
anything.

`python3 tools/art/review.py /tmp/sheets` puts every picture on magenta beside you, to look for cut edges, drawn-in ground and wrong scale.

## Maps

`levels.py` describes each map: terrain, roads, objects, people, exits, things to look at. `scene.py` paints and checks it.
`maps.py` writes nothing for the game while any map has a problem.

- **Roads are routes**, lists of points. Every end is at the map's edge or an entrance.
- **Room to walk.** Blocking things leave a gap you fit through, and everything can be reached from where you start.
- **What the story says is there, is there**, and is drawn.
- **Things laid over others** (an open safe over a shut one) are "people" on the map that the story shows and hides.

## Sound

`tools/sound/rain.py` makes the one sound, a loop of 32 seconds: rain, a clock ticking, and a few notes over them.
