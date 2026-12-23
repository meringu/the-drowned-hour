//! Maps as tools/art/maps.py writes them: pixels from the bottom-left corner, y up.

use bevy::math::{Rect, Vec2};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct MapData {
    pub width: f32,
    pub height: f32,
    /// The ground drawn as one image, flat things (rugs, fences, windows) included.
    pub ground: String,
    /// Where your feet go when nothing else says.
    pub spawn: [f32; 2],
    /// 16 px cells nothing walks on, bottom row first: '#' blocked, '.' open.
    pub blocked: Vec<String>,
    pub objects: Vec<Object>,
    /// What is drawn into the ground (a door in a wall, the dam): nothing to spawn, but tapped like the rest.
    #[serde(default)]
    pub flat: Vec<Object>,
    pub people: Vec<Person>,
    #[serde(default)]
    pub exits: Vec<Exit>,
    #[serde(default)]
    pub things: Vec<Thing>,
    /// Things that come and go as the story says (a note on a mat, an open safe), and somebody in bed.
    #[serde(default)]
    pub extras: Vec<Person>,
    /// The night on a map: one sheet over everything on it, ground and whoever stands there, clear round its lights.
    #[serde(default)]
    pub dark: Option<String>,
    /// Things that move while the story says so (the mill wheel, a pendulum): frames laid over an object.
    #[serde(default)]
    pub animations: Vec<Anim>,
    /// A river's channel, where ripples run while it flows.
    #[serde(default)]
    pub stream: Option<Stream>,
}

#[derive(Deserialize)]
pub struct Anim {
    /// What moves, for `Story::animated`.
    pub name: String,
    /// The frames' bottom-left corner.
    pub x: f32,
    pub y: f32,
    /// The base of the object it lies over, for its depth.
    pub base: f32,
    /// Frame 0 is the thing standing still.
    pub frames: Vec<String>,
}

#[derive(Deserialize)]
pub struct Stream {
    /// The open water's left and right edges.
    pub x: [f32; 2],
    /// Rows where something flat lies over the water (a gate): no ripples there.
    pub skip: Vec<[f32; 2]>,
}

#[derive(Deserialize)]
pub struct Object {
    pub name: String,
    pub sprite: String,
    /// Bottom-left corner of the sprite.
    pub x: f32,
    pub y: f32,
    /// The sprite's size.
    pub w: f32,
    pub h: f32,
    /// The ground it stands on: [x0, y0, x1, y1].
    pub foot: Option<[f32; 4]>,
}

#[derive(Deserialize, Clone)]
pub struct Person {
    pub name: String,
    pub sprite: String,
    /// Where their feet are.
    pub x: f32,
    pub y: f32,
    /// The picture's size, 32 by 32 for people.
    #[serde(default = "person_size")]
    pub w: f32,
    #[serde(default = "person_size")]
    pub h: f32,
    /// How far off the floor they are: somebody on a ladder.
    #[serde(default)]
    pub up: f32,
    /// Whether it is in the way. People are; a note on a mat isn't.
    #[serde(default = "in_the_way")]
    pub blocks: bool,
}

fn person_size() -> f32 {
    32.0
}

fn in_the_way() -> bool {
    true
}

/// A spot that leads somewhere: a door, a ladder, or the end of a road.
#[derive(Deserialize, Clone)]
pub struct Exit {
    pub x: f32,
    pub y: f32,
    pub to: String,
    /// The door's name, the same on both sides (a building's name in town).
    pub door: String,
    /// Where your feet land in `to`.
    pub arrive: Option<[f32; 2]>,
    /// The ground that is the way out (left, bottom, right, top): the whole width of a road's end, a flight of steps. Feet on
    /// it go through, a tap on it is a tap on the way out, and there is no ground beyond it.
    pub zone: [f32; 4],
    /// Where you stand after coming in by it from the other side: just off the zone.
    pub back: [f32; 2],
}

impl Exit {
    pub fn zone(&self) -> Rect {
        let [x0, y0, x1, y1] = self.zone;
        Rect::new(x0, y0, x1, y1)
    }

    /// Whether these feet are on the way out.
    pub fn holds(&self, feet: Vec2) -> bool {
        self.zone().contains(feet)
    }
}

/// Something to tap and look at.
#[derive(Deserialize, Clone)]
pub struct Thing {
    pub name: String,
    pub x: f32,
    pub y: f32,
}

macro_rules! maps {
    ($($name:literal),*) => {
        pub const MAP_NAMES: &[&str] = &[$($name),*];
        pub static MAPS: LazyLock<HashMap<&'static str, MapData>> = LazyLock::new(|| {
            HashMap::from([$((
                $name,
                serde_json::from_str(include_str!(concat!("../../assets/maps/", $name, ".json")))
                    .expect($name),
            )),*])
        });
    };
}

maps!(
    "square", "lane", "inn", "post", "police", "tower", "surgery", "bedroom", "yard", "office", "bank", "foot", "cottage", "gallery", "top"
);

pub fn get(name: &str) -> &'static MapData {
    MAPS.get(name).unwrap_or_else(|| &MAPS["square"])
}
