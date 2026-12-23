# Art

Chunky hand-placed pixels and flat colour, at night, in the rain. Every pixel comes from one fixed palette and every sprite follows the
same size rules.

## Palette

32 colours in 8 ramps (`tools/art/palette.py`; `src/ui.rs` has the interface's). Interface and text use them too.

- **Night is made by stepping colours along their ramp**, never by tinting.
- **Light means something.** Every lamp and lit window lights the ground round it, and a lit window means that somebody is up.
- **Outlines.** People and anything you can tap have a 1 px `ink` outline. Terrain and buildings use the darkest colour of their own ramp.
- No anti-aliasing, no noise.

## Buildings and street things

- Every building is laid out in code from one kit (`tools/art/buildings.py`): the same doors, windows, storeys and roofs. `props.py` lays out street
  things and furniture.
- **PixelLab then redraws each layout** (`redraw.py`) with real brick, tile, wood and shading, keeping its size, view and parts where they are. The layout
  is a plan, not the picture: nothing goes on a map as flat as the code draws it.
- **One view:** straight from the front, with the roof sloping back. Street things (`props.py`) are seen the same way.
- **One place and time:** a small English town in the 1920s. A picture made for another setting is drawn again.

## Sizes

| Thing | Size |
|---|---|
| Grid, ground tiles | 16 px |
| People | 32×32 picture, about 26 px tall, feet on the bottom row, 8 directions |
| Doors | 16×30 px, on every building: taller than the people who use them |
| Buildings | Ground floor 36 px, upper floor 28 px, roof 26 px |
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
| `buildings.py`, `props.py`, on `draw.py` | The layouts of buildings, street things and furniture |
| `redraw.py` | Has PixelLab redraw the layouts into `art/pixellab/redrawn`. Run by hand, about 3 US cents a picture |
| `build.py` | Raw PixelLab pictures snapped to the palette, trimmed, cleaned of drawn-in ground |
| `walks.py` | Your walk and Wren's, one sheet each |
| `font.py` | The font, drawn glyph by glyph |
| `title.py` | The title's backdrop and logo, the page's icons |
| `maps.py`, from `levels.py` | Every map: its ground, its JSON for the game, its sheet of dark, and an overview in `docs/maps` |
| `world.py` | `docs/maps/world.png`: every outdoor map where it lies |
| `scenes.py` | The full-screen pictures |
| `qc.py` | The checks: pin holes, scale, pictures cut off at an edge, lines cut off from their sprite, pictures nothing uses |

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
- **One world.** `WORLD` says where each outdoor map lies. Roads, waters and hedges that leave one map come in at the facing side of the next, in
  line. No two maps lie over each other, and a way that takes more minutes is longer.
- **Everything stands where such a thing would.** Tables in `levels.py` say what is on a road, by a road, by water, or against a wall. A name in
  none of them is a problem.
- **Ways out are areas**, not points: the whole width of a road's end, a door's step, a room's gap. No ground you can walk on lies beyond one.
- **Nothing on a back wall is hidden** by furniture in front of it.
- **Every light comes from something drawn**: a lamp, a lit window, a lit thing.
- **Things laid over others** (an open safe over a shut one) are "people" on the map that the story shows and hides.

## Sound

`tools/sound/rain.py` makes the one sound, a loop of 32 seconds: rain, a clock ticking, and a few notes over them.
