//! Spawns a map: the ground image, every object and person standing on it, its doors and things to look at,
//! and what blocks walking.

use super::{CurrentMap, Exit, MapData, MapEntity, Recast};
use super::TILE;
use crate::nav::NavGrid;
use crate::story::Story;
use crate::z::ZSync;
use bevy::{prelude::*, sprite::Anchor};
use bevy_rapier2d::prelude::*;

/// Someone to talk to.
#[derive(Component)]
pub struct Npc {
    /// Who they are in the story ("wren"; a second spot for the same person is "wren_lane").
    pub name: String,
    /// Their sprite without the direction: "textures/town/characters/wren".
    pub sprite: String,
    pub feet: Vec2,
    /// How far above their feet's spot they are drawn: somebody on a ladder.
    pub up: f32,
    /// Their picture's width: 32 for most, more for somebody in bed. Tapped anywhere on it.
    pub width: f32,
}

impl Npc {
    pub fn who(&self) -> &str {
        self.name.split('_').next().unwrap_or(&self.name)
    }
}

/// A door, steps or a road's end. `rect` is the building to tap, if it has one: a tap on the exit's zone counts as well.
#[derive(Component, Clone)]
pub struct ExitSpot {
    pub exit: Exit,
    pub rect: Option<Rect>,
}

/// Something to look at.
#[derive(Component)]
pub struct ThingSpot {
    pub name: String,
    pub at: Vec2,
    /// The sprite of the object it is about, if it has one: tapping it looks too.
    pub picture: Option<Rect>,
}

/// The sprite of a person (a child of their entity).
#[derive(Component)]
pub struct Body;

/// People, and things that come and go, placed again when the story moves someone.
#[derive(Component)]
pub struct Cast;

/// Something that moves while the story says so: its frames, stepped through at `FRAME_SECONDS` each.
#[derive(Component)]
pub struct Turning {
    pub what: String,
    pub frames: Vec<Handle<Image>>,
    pub shown: usize,
}

const FRAME_SECONDS: f32 = 0.12;

/// A ripple on a flowing river: a short light streak running down the channel, in whole pixels.
#[derive(Component)]
pub struct Ripple {
    x: f32,
    y: f32,
    speed: f32,
}

/// The frame each moving thing shows: stepping round while `Story::animated`, else frame 0 (standing still).
pub fn turn(time: Res<Time>, story: Res<Story>, current: Res<CurrentMap>, mut q: Query<(&mut Turning, &mut Sprite)>) {
    for (mut t, mut sprite) in &mut q {
        let k = if t.what == "clock" {
            // the tower's clock tells the time: a face for every five minutes
            (story.now / 5).clamp(0, t.frames.len() as i32 - 1) as usize
        } else if story.animated(&current.name, &t.what) {
            (time.elapsed_secs() / FRAME_SECONDS) as usize % t.frames.len()
        } else {
            0
        };
        if k != t.shown {
            t.shown = k;
            sprite.image = t.frames[k].clone();
        }
    }
}

/// Ripples run downstream (south) while the river flows, and are gone while it lies still.
pub fn flow(
    time: Res<Time>,
    story: Res<Story>,
    current: Res<CurrentMap>,
    mut q: Query<(&mut Ripple, &mut Transform, &mut Visibility)>,
) {
    let flowing = story.flowing(&current.name);
    let Some(stream) = super::get(&current.name).stream.as_ref() else {
        return;
    };
    for (mut r, mut tf, mut vis) in &mut q {
        if !flowing {
            *vis = Visibility::Hidden;
            continue;
        }
        r.y -= r.speed * time.delta_secs();
        if r.y < 0.0 {
            r.y += current.size.y;
        }
        let y = r.y.round();
        let hidden = stream.skip.iter().any(|[a, b]| y >= a - 2.0 && y <= b + 1.0);
        *vis = if hidden { Visibility::Hidden } else { Visibility::Inherited };
        tf.translation.x = r.x;
        tf.translation.y = y;
    }
}

const FEET_RADIUS: f32 = 5.0;
/// The z of a dark map's dark sheet: above anything standing (`z::depth` is about 10), below the interface (500).
pub const DARK_Z: f32 = 20.0;

/// Mark everything a map blocks on the walking grid; returns the solid rectangles (centre, half size).
pub fn block(map: &MapData, nav: &mut NavGrid, present: &dyn Fn(&str) -> bool) -> Vec<(Vec2, Vec2)> {
    let mut solid = vec![];
    for o in &map.objects {
        if let Some([x0, y0, x1, y1]) = o.foot {
            solid.push((
                Vec2::new(x0 + x1, y0 + y1) / 2.0,
                Vec2::new(x1 - x0, y1 - y0) / 2.0,
            ));
        }
    }
    // water, walls and fences: one rectangle per run of blocked cells in a row
    for (row, cells) in map.blocked.iter().enumerate() {
        let y = (row as f32 + 0.5) * TILE;
        let mut start = None;
        for (i, c) in cells.chars().chain(['.']).enumerate() {
            match (c == '#', start) {
                (true, None) => start = Some(i),
                (false, Some(s)) => {
                    let half = (i - s) as f32 * TILE / 2.0;
                    solid.push((
                        Vec2::new(s as f32 * TILE + half, y),
                        Vec2::new(half, TILE / 2.0),
                    ));
                    start = None;
                }
                _ => {}
            }
        }
    }
    for p in map.people.iter().chain(&map.extras).filter(|p| p.blocks && present(&p.name)) {
        let (up, half) = feet(p);
        nav.block_rect(Vec2::new(p.x, p.y + up), half);
    }
    for (centre, half) in &solid {
        nav.block_rect(*centre, *half);
    }
    solid
}

/// The picture of the way in by a door, where it isn't the door's own name.
fn door_picture(door: &str) -> &'static str {
    match door {
        "post" => "post_office",
        "tower" => "clock_tower",
        "police" => "police_station",
        "office" => "mill",
        "gallery" => "gallery_door",
        "steps" => "dam_steps",
        "police_back" => "back_door",
        "stairs" => "stairs_up",
        _ => "",
    }
}

/// Whether an object is the picture of a thing to look at, which may go by another name.
fn is_picture_of(object: &str, thing: &str) -> bool {
    match thing {
        "bus_stop" => matches!(object, "bus_stop_sign" | "bench"),
        "tamblin_house" => object == "row_house",
        "sedge_house" => object == "row_house_b",
        "basket" => object == "waste_basket",
        "tray" => object == "post_counter",
        "cell" => object == "cell_door",
        "ledger" => object == "workbench_ledger",
        "desk" => object == "doctor_desk",
        "umbrella_stand" => matches!(object, "stand" | "stand_empty"),
        "cabinet" => object == "medicine_cabinet",
        "book" => object == "night_table",
        "bedroom_window" => object == "window",
        "race_gate" => matches!(object, "race_gate" | "race_gate_down"),
        "safe" => matches!(object, "safe" | "safe_open"),
        "crake_desk" => object == "office_desk",
        _ => object == thing,
    }
}

/// How far up from the feet, and how big (half sizes), the ground is that somebody or something is in the way of.
fn feet(p: &super::data::Person) -> (f32, Vec2) {
    if p.w > 32.0 || p.h > 32.0 { (5.0, Vec2::new(p.w * 0.36, 5.0)) } else { (4.0, Vec2::splat(FEET_RADIUS)) }
}

fn standing(commands: &mut Commands, asset_server: &AssetServer, sprite: &str, at: Vec2, up: f32) -> Entity {
    commands
        .spawn((
            MapEntity,
            Transform::from_translation(at.extend(0.0)),
            Visibility::default(),
        ))
        .with_children(|parent| {
            parent.spawn((
                Sprite::from_image(asset_server.load(sprite.to_string())),
                Anchor::BOTTOM_LEFT,
                Transform::from_xyz(0.0, up, 0.0),
                ZSync(0.0),
                Body,
            ));
        })
        .id()
}

pub fn spawn(
    commands: &mut Commands,
    asset_server: &AssetServer,
    nav: &mut NavGrid,
    name: &str,
    map: &'static MapData,
    story: &Story,
) {
    commands.spawn((
        MapEntity,
        Sprite::from_image(asset_server.load(&map.ground)),
        Anchor::BOTTOM_LEFT,
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
    if let Some(dark) = &map.dark {
        // over everything standing on the map (their z is about 10), under the interface
        commands.spawn((
            MapEntity,
            Sprite::from_image(asset_server.load(dark)),
            Anchor::BOTTOM_LEFT,
            Transform::from_xyz(0.0, 0.0, DARK_Z),
        ));
    }
    for o in &map.objects {
        standing(commands, asset_server, &o.sprite, Vec2::new(o.x, o.y), 0.0);
    }
    for a in &map.animations {
        let frames: Vec<Handle<Image>> = a.frames.iter().map(|f| asset_server.load(f)).collect();
        commands.spawn((
            MapEntity,
            Sprite::from_image(frames[0].clone()),
            Anchor::BOTTOM_LEFT,
            // just in front of the object it lies over
            Transform::from_xyz(a.x, a.y, crate::z::depth(a.base) + 0.0005),
            Turning { what: a.name.clone(), frames, shown: 0 },
        ));
    }
    if let Some(stream) = &map.stream {
        // ripples spread down the channel, each at its own pace (fixed, so every visit looks the same)
        let n = (map.height / 24.0) as usize;
        for i in 0..n {
            let h = (i as u32).wrapping_mul(2_654_435_761);
            let x = (stream.x[0] + (h % 1000) as f32 / 1000.0 * (stream.x[1] - stream.x[0] - 4.0)).round();
            let y = i as f32 * map.height / n as f32 + (h >> 10) as f32 % 12.0;
            let len = 2.0 + (h >> 4) as f32 % 3.0;
            commands.spawn((
                MapEntity,
                Sprite::from_color(Color::srgb_u8(0xb8, 0xec, 0xf2), Vec2::new(1.0, len)),
                Anchor::BOTTOM_LEFT,
                Transform::from_xyz(x, y.round(), 0.5),
                Visibility::Hidden,
                Ripple { x, y, speed: 14.0 + (h >> 7) as f32 % 10.0 },
            ));
        }
    }
    for e in &map.exits {
        // in town, tapping the building goes in by its door
        let named = |n: &str| map.objects.iter().chain(&map.flat).find(|o| o.name == n);
        let rect = named(&e.door)
            .or_else(|| named(door_picture(&e.door)))
            .or_else(|| named("steps_head").filter(|_| e.door == "steps"))
            .map(|o| Rect::new(o.x, o.y, o.x + o.w, o.y + o.h));
        commands.spawn((
            MapEntity,
            Transform::from_xyz(e.x, e.y, 0.0),
            ExitSpot {
                exit: e.clone(),
                rect,
            },
        ));
    }
    for (name, at, picture) in things(map) {
        commands.spawn((MapEntity, ThingSpot { name, at, picture }));
    }
    let present = |who: &str| story.present(name, who);
    for (centre, half) in block(map, nav, &present) {
        commands.spawn((
            MapEntity,
            Transform::from_translation(centre.extend(0.0)),
            RigidBody::Fixed,
            Collider::cuboid(half.x, half.y),
        ));
    }
    cast(commands, asset_server, name, map, story);
}

/// Everything to look at on a map: its name, its spot and its picture. A thing drawn more than once (two
/// windows) can be looked at at every copy, from the same side.
fn things(map: &MapData) -> Vec<(String, Vec2, Option<Rect>)> {
    let mut out: Vec<(String, Vec2, Option<Rect>)> = map
        .things
        .iter()
        .map(|t| {
            let at = Vec2::new(t.x, t.y);
            (t.name.clone(), at, picture_rect(map, &t.name, at))
        })
        .collect();
    let own = out.clone();
    for o in map.objects.iter().chain(&map.flat) {
        let r = Rect::new(o.x, o.y, o.x + o.w, o.y + o.h);
        if own.iter().any(|(_, _, p)| *p == Some(r)) {
            continue;
        }
        let like = own.iter().filter(|(n, _, p)| p.is_some() && is_picture_of(&o.name, n));
        let nearest = like.min_by(|a, b| a.1.distance(r.center()).total_cmp(&b.1.distance(r.center())));
        if let Some((name, at, Some(p))) = nearest {
            out.push((name.clone(), *at - p.min + r.min, Some(r)));
        }
    }
    out
}

/// The sprite rectangle of the object a thing to look at is about: the nearest one of its picture.
pub(crate) fn picture_rect(map: &MapData, name: &str, at: Vec2) -> Option<Rect> {
    let extras = map.extras.iter().map(|p| (&p.name, Rect::new(p.x - p.w / 2.0, p.y, p.x + p.w / 2.0, p.y + p.h)));
    map.objects
        .iter()
        .chain(&map.flat)
        .map(|o| (&o.name, Rect::new(o.x, o.y, o.x + o.w, o.y + o.h)))
        .chain(extras)
        .filter(|(o, _)| is_picture_of(o, name))
        .map(|(_, r)| r)
        .filter(|r| edge_distance(r, at) <= 48.0)
        .min_by(|a, b| edge_distance(a, at).total_cmp(&edge_distance(b, at)))
}

/// How far a point is from a rectangle (0 inside it). A tall sprite's spot is at its foot, far from its middle.
fn edge_distance(r: &Rect, p: Vec2) -> f32 {
    let nearest = p.clamp(r.min, r.max);
    nearest.distance(p)
}

/// The people and things the story has on this map right now.
fn cast(commands: &mut Commands, asset_server: &AssetServer, name: &str, map: &MapData, story: &Story) {
    for p in map.people.iter().chain(&map.extras).filter(|p| story.present(name, &p.name)) {
        // the feet are in the middle of the picture's bottom row, however wide it is
        let id = standing(commands, asset_server, &p.sprite, Vec2::new(p.x - p.w / 2.0, p.y), p.up);
        let base = body_sprite(&p.sprite);
        commands
            .entity(id)
            .insert((
                Cast,
                Npc {
                    name: p.name.clone(),
                    sprite: base.to_string(),
                    feet: Vec2::new(p.x, p.y),
                    up: p.up,
                    width: p.w,
                },
            ))
            .with_children(|parent| {
                if p.blocks {
                    let (up, half) = feet(p);
                    parent.spawn((
                        Transform::from_xyz(p.w / 2.0, up, 0.0),
                        RigidBody::Fixed,
                        if p.w > 32.0 || p.h > 32.0 { Collider::cuboid(half.x, half.y) } else { Collider::ball(FEET_RADIUS) },
                    ));
                }
            });
    }
}

/// Place the cast again after the story moved someone (a person blocks a different cell now).
pub fn recast(
    mut requests: MessageReader<Recast>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    current: Res<CurrentMap>,
    story: Res<Story>,
    mut nav: ResMut<NavGrid>,
    cast_q: Query<Entity, With<Cast>>,
) {
    if requests.read().count() == 0 {
        return;
    }
    for e in &cast_q {
        commands.entity(e).despawn();
    }
    let map = super::get(&current.name);
    *nav = NavGrid::for_size(Vec2::new(map.width, map.height));
    let present = |who: &str| story.present(&current.name, who);
    block(map, &mut nav, &present);
    cast(&mut commands, &asset_server, &current.name, map, &story);
}

/// The directions a person can be drawn facing (`<name>_<direction>.png`).
pub const DIRECTIONS: [&str; 8] = ["south", "south-west", "west", "north-west", "north", "north-east", "east", "south-east"];

/// A person's sprite for `Npc::sprite`: without the direction if they are drawn facing several ways
/// ("textures/town/characters/wren" for "wren_west.png"), else the one sprite as it is.
pub fn body_sprite(sprite: &str) -> String {
    match sprite.strip_suffix(".png").and_then(|s| s.rsplit_once('_')) {
        Some((base, dir)) if DIRECTIONS.contains(&dir) => base.to_string(),
        _ => sprite.to_string(),
    }
}

/// Turn a person to look at a point: their sprite for that direction, if they have sprites by direction.
pub fn face_towards(npc: &Npc, at: Vec2) -> Option<String> {
    if npc.sprite.ends_with(".png") {
        return None; // one sprite (somebody in bed)
    }
    let d = at - npc.feet;
    let angle = d.y.atan2(d.x).to_degrees();
    let dir = match angle {
        a if (-22.5..22.5).contains(&a) => "east",
        a if (22.5..67.5).contains(&a) => "north-east",
        a if (67.5..112.5).contains(&a) => "north",
        a if (112.5..157.5).contains(&a) => "north-west",
        a if (-67.5..-22.5).contains(&a) => "south-east",
        a if (-112.5..-67.5).contains(&a) => "south",
        a if (-157.5..-112.5).contains(&a) => "south-west",
        _ => "west",
    };
    Some(format!("{}_{dir}.png", npc.sprite))
}
