# The Drowned Hour

![Clippy](https://github.com/meringu/the-drowned-hour/actions/workflows/clippy_check.yml/badge.svg)

A mystery for phones and desktop browsers. You get off the last bus to Lowmere at two minutes past eleven. At midnight the dam
breaks and you drown, and it is eleven o'clock again. You keep nothing but what you have written in your notebook.

Play it at https://meringu.github.io/the-drowned-hour/

Pictures made with [PixelLab](https://www.pixellab.ai), built with [Bevy](https://bevy.org) on the engine of
[Beyond the Wyrmwood](https://github.com/meringu/beyond-the-wyrmwood).

## Docs

| | |
|---|---|
| [docs/game-design.md](docs/game-design.md) | How it plays, and why |
| [docs/art.md](docs/art.md) | The palette, sizes, and how the pictures and maps are made |
| [docs/architecture.md](docs/architecture.md) | How the code is laid out, the decisions behind it, and how it is tested |
| [docs/story.md](docs/story.md) | **The whole solution**: the truth, the timetable, the clues and the endings |

The code in `src/story` and the pictures in `docs/maps` give the story away too.

## Development

You need [Rust](https://rustup.rs/), and [Trunk](https://trunkrs.dev/) for the web build.

```
cargo run                          # play it in a window
trunk serve                        # play it in a browser, rebuilt on every change
cargo test                         # plays the whole game too, in seconds
cargo clippy --all-targets -- -D warnings
python3 tools/art/make.py          # redraw every picture and map from art/ (needs Pillow)
```

Every push to `main` is checked by CI and published to the site.
