# Architecture

A Bevy game in Rust, built for the web with [trunk](https://trunkrs.dev). No server: the game is files on GitHub Pages, and the save stays in
the player's browser.

## The code

| File | What it holds |
|---|---|
| `src/main.rs` | The app, its plugins, and the mode the game is in (title, walking, talking, notebook, credits) |
| `src/story.rs` | The state of the story and the steps that change it |
| `src/story/clock.rs` | The timetable: who is where at which minute, and what happens then |
| `src/story/people.rs`, `things.rs` | What everybody says, and what everything looks like and does |
| `src/story/facts.rs`, `hints.rs`, `ending.rs` | The notebook's entries, the questions and their hints, the last hour |
| `src/map.rs`, `src/map/` | Loading one map at a time (`data.rs` reads it, `objects.rs` puts it on screen) |
| `src/player.rs`, `nav.rs`, `follow.rs` | Walking, the walking grid, and Wren behind you |
| `src/interact.rs` | What a tap or the action key is aimed at |
| `src/keys.rs` | The keys, and whether a finger, mouse or keyboard was used last |
| `src/talk.rs`, `notebook.rs` | Talks and choices, and the notebook |
| `src/screen.rs`, `ui.rs`, `font.rs`, `z.rs`, `rain.rs` | The virtual screen, the interface, the pixel font, what is in front of what, the rain |
| `src/title.rs`, `credits.rs`, `music.rs` | The title, the end, the sound |
| `src/save.rs`, `preload.rs`, `build.rs` | The save, and loading everything up front |
| `src/live.rs`, `src/debug.rs` | Tests |
| `web/`, `index.html` | The page, its icons, and the worker that keeps it playable offline |

## Decisions

### The story is a value

`Story` is the whole state, and it is what gets saved. A talk is a list of `Step`s, and `Story::apply` is the only thing that changes
the story. So the game can be played, start to end, without a screen.

- `flags` are so in this hour and go at midnight. `ever` and the notebook are kept.
- The clock is a number of minutes. `Pass` moves it, and then plays whatever the timetable has for those minutes where you are.
- Who is where is worked out from the minute and the flags (`Story::cast`), never remembered.
- The question the hints are about is worked out from the notebook (`Story::question`).

### The screen

The short side of the window shows about 240 virtual pixels, scaled by the whole number that comes closest, and the long side
shows as much of the world as fits. Whole numbers keep every pixel square and the same size, whichever way a phone is held.

### Taps

You tap pictures, not points: anywhere on a person or a thing, with a few pixels to spare for a finger. Where two overlap, the one
in front wins. A picture laid over another (an open safe over a shut one) is listed among a map's people, but never takes a
person's tap (`Story::overlay`).

### Saves

The game saves on every change of map, after every talk, and every few seconds while you walk. One save, with a version number: a save
from another version starts afresh. A save from a newer game than this copy of the page is never written over.

### Loading and offline

`build.rs` lists every picture and sound named in the code or a map, and the title screen loads them all. After one visit the game plays
offline: `web/sw.js` keeps each file it fetches and uses the kept one only without a network.

A save belongs to the address it was made at. When the site's address changes, the old one only redirects, so `web/sw.js` (kept by the browser from an
earlier visit) takes the save along to the new address, and `index.html` puts it in place unless there is one already.

The site is served from a folder (`/the-drowned-hour/`), so no path in the page starts with `/`.

## Testing

1. **The story** (`src/story/tests.rs`): routes from the first hour to each ending, with no screen. Every entry in the notebook has to be found, every
   line has to fit its box, and the winning route has to be done by 11:40.
2. **Through the screen** (`src/live.rs`): the same routes, act by act, in the real app without its window, graphics and sound, by finger with
   the phone sideways and upright, and by keyboard. After every act the clock and the place have to be what the story said.
3. **The maps** (`src/interact.rs`, `src/map.rs`): everything can be reached and tapped, on every map, in every part of the hour. No ground lies beyond a way out, and
   every way out is tried in the real app, tapped all over and walked into with the keys (`src/live.rs`).
4. **The lines** (`src/story/tests.rs`): every line is said by everybody, in every place they can be, through the hour, and has to point only at
   what is there. `cargo test lines_only -- --nocapture` lists them by place, to read through.
5. **The browser** (`tools/smoke.cjs`): opens every map in a phone-sized browser and takes screenshots. For looks, not logic.

```
cargo test
trunk build --release && node tools/smoke.cjs dist /tmp/smoke      # ONLY=square,surgery for a few
```

## Publishing

A push to `main` runs Clippy and the tests, and builds and publishes the game to GitHub Pages (`.github/workflows`).
