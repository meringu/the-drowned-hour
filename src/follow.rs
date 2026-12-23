//! Wren walks behind you once she has come along: along the trail your feet leave, a step behind, turning the way
//! Wren walks.

use crate::map::CurrentMap;
use crate::player::{FEET, Player};
use crate::story::Story;
use bevy::{prelude::*, sprite::Anchor};
use std::collections::VecDeque;

/// How far behind your feet Wren walks, along the way you went.
const GAP: f32 = 18.0;
/// How far to the side Wren stands on arriving somewhere.
const SIDE: f32 = 18.0;
const SPRITES: &str = "textures/town/characters/wren";
/// A walk sheet (`<name>_walk.png`): one row per direction in `WALK_ROWS` order, `WALK_FRAMES` 32 px frames a row
/// (tools/art/walks.py). The still sprites are `<name>_<direction>.png`.
const WALK_ROWS: [&str; 8] = ["south", "south-west", "west", "north-west", "north", "north-east", "east", "south-east"];
const WALK_FRAMES: usize = 6;
/// Seconds a walk frame shows.
const FRAME: f32 = 0.1;
/// A jump of you further than this in a frame is the story placing you (walking is a few pixels a frame).
const TELEPORT: f32 = 40.0;
/// How long you stand still before Wren steps up beside you.
const STOP_SECONDS: f32 = 0.4;
/// Wren's walking pace: yours (so Wren's legs keep time with yours), a little quicker to keep up, and a trot
/// when far behind.
const PACE: f32 = crate::player::WALKING_SPEED;
const KEEP_UP: f32 = 1.15;
const TROT: f32 = 1.6;
/// How long Wren pauses before dropping the walk for the standing pose, so a frame without a step doesn't flicker.
const PAUSE: f32 = 0.15;
/// How near Wren stops to someone's feet: no closer, so Wren never stands over them.
const KEEP_OFF: f32 = 14.0;

#[derive(Component)]
pub struct Follower {
    /// Where your feet have been, oldest first.
    trail: VecDeque<Vec2>,
    pub feet: Vec2,
    dir: &'static str,
    /// The direction the sprite shows.
    shown: &'static str,
    map: String,
    walked: f32,
    /// Seconds since you last moved.
    still: f32,
    /// Seconds since Wren last stepped.
    paused: f32,
    /// Wren's recent velocity, smoothed, for the way Wren faces.
    heading: Vec2,
    /// Where your feet were last frame.
    last_me: Vec2,
}

pub struct FollowPlugin;

impl Plugin for FollowPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, follow.after(crate::player::Walked));
    }
}

/// The 8-way direction of a step, as the character sprites name them.
pub fn direction(d: Vec2) -> &'static str {
    let angle = d.y.atan2(d.x).to_degrees();
    match angle {
        a if (-22.5..22.5).contains(&a) => "east",
        a if (22.5..67.5).contains(&a) => "north-east",
        a if (67.5..112.5).contains(&a) => "north",
        a if (112.5..157.5).contains(&a) => "north-west",
        a if (-67.5..-22.5).contains(&a) => "south-east",
        a if (-112.5..-67.5).contains(&a) => "south",
        a if (-157.5..-112.5).contains(&a) => "south-west",
        _ => "west",
    }
}

/// The point `gap` pixels back along a trail from its newest end (or its oldest point, if it's shorter).
pub fn behind(trail: &VecDeque<Vec2>, gap: f32) -> Option<Vec2> {
    let mut left = gap;
    let mut it = trail.iter().rev();
    let mut at = *it.next()?;
    for &p in it {
        let d = at.distance(p);
        if d >= left {
            return Some(at.lerp(p, left / d));
        }
        left -= d;
        at = p;
    }
    Some(at)
}

#[allow(clippy::too_many_arguments)]
fn follow(
    mut commands: Commands,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    story: Res<Story>,
    current: Res<CurrentMap>,
    player: Single<&Transform, With<Player>>,
    people: Query<&crate::map::Npc>,
    nav: Res<crate::nav::NavGrid>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut walk_layout: Local<Option<Handle<TextureAtlasLayout>>>,
    mut followers: Query<(Entity, &mut Follower, &mut Transform, &mut Sprite), Without<Player>>,
) {
    let me = player.translation.truncate() + FEET;
    let joined = story.along(&current.name);
    // beside you, on the side towards the nearer edge of the map (where you most likely came from), so Wren
    // never stands over you
    let beside = me + Vec2::new(if me.x < current.size.x / 2.0 { -SIDE } else { SIDE }, 1.0);
    let Ok((e, mut f, mut tf, mut sprite)) = followers.single_mut() else {
        if joined {
            let feet = beside;
            commands.spawn((
                Follower { trail: VecDeque::from([feet, me]), feet, dir: "east", shown: "east", map: current.name.clone(), walked: 0.0, still: 0.0, paused: 0.0, heading: Vec2::ZERO, last_me: me },
                Sprite::from_image(asset_server.load(format!("{SPRITES}_east.png"))),
                Anchor::BOTTOM_CENTER,
                Transform::from_translation(feet.extend(crate::z::depth(feet.y))),
            ));
        }
        return;
    };
    if !joined {
        commands.entity(e).despawn();
        return;
    }
    if f.map != current.name {
        // through a door: Wren comes through right behind you
        f.map = current.name.clone();
        f.trail = VecDeque::from([beside, me]);
        f.feet = beside;
    }
    // the story put you somewhere (back at the bus stop): Wren is there beside you at once, not walking the old trail
    if me.distance(f.last_me) > TELEPORT {
        f.trail = VecDeque::from([beside, me]);
        f.feet = beside;
    }
    // the trail's newest point slides along with you, so the spot behind you moves smoothly every frame rather
    // than in jumps each time a point is added
    let n = f.trail.len();
    if n >= 2 && f.trail[n - 2].distance(me) <= 2.0 {
        f.trail[n - 1] = me;
    } else {
        f.trail.push_back(me);
    }
    let dt = time.delta_secs();
    if me.distance(f.last_me) > 0.01 {
        f.still = 0.0;
    } else {
        f.still += dt;
    }
    f.last_me = me;
    while f.trail.len() > 200 {
        f.trail.pop_front();
    }
    // a step behind you, or further back if that's where someone stands
    let feet: Vec<Vec2> = people.iter().map(|n| n.feet).collect();
    // when you turn back the way you came, or set off after Wren stepped up beside you, the spot a step back along your
    // trail is under you: Wren follows on from where Wren stands, never through you
    if folds_back(&f.trail, me) {
        f.trail = VecDeque::from([f.feet, me]);
    }
    let mut to = clear_of(&f.trail, &feet).unwrap_or(f.feet);
    // once you stop, Wren steps up beside you rather than stand behind you, where Wren's sprite would cover yours
    // (walking up the screen, a step behind is in front of you)
    if f.still > STOP_SECONDS
        && let Some(spot) = beside_you(me, f.feet, &feet, |p| nav.walkable(nav.cell_at(p)))
    {
        to = spot;
    }
    // Wren walks at your pace (a trot when far behind), so changing spots is a step, not a jump; a new map or a
    // long way off is a jump
    let far = to.distance(f.feet);
    let most = PACE * if far > 2.0 * GAP { TROT } else { KEEP_UP } * dt;
    if far > most && far < 3.0 * GAP {
        to = f.feet + (to - f.feet).normalize() * most;
    }
    let step = to - f.feet;
    (f.walked, f.paused, f.heading) = stride(f.walked, f.paused, f.heading, step, dt);
    if f.walked > 0.0 && f.heading.length() > 5.0 {
        f.dir = direction(f.heading);
    }
    f.feet = to;
    // not rounded to whole pixels: the camera keeps the screen crisp, and a rounded Wren shuddered beside you
    tf.translation.x = f.feet.x;
    tf.translation.y = f.feet.y;
    // no parent to give it depth (ZSync needs one): straight from the feet, like a tree's base
    tf.translation.z = crate::z::depth(f.feet.y);
    let (dir, walked) = (f.dir, f.walked);
    show(SPRITES, dir, walked, &mut f.shown, &mut sprite, &asset_server, &mut layouts, &mut walk_layout);
}

/// Wren's walk after a step of `step` over `dt` seconds: the walk clock runs by distance (one frame per tenth
/// of a second at your pace, so Wren's legs match the ground), stopping only after a `PAUSE` with no step; the
/// heading eases toward the step so one odd frame doesn't turn Wren around.
fn stride(walked: f32, paused: f32, heading: Vec2, step: Vec2, dt: f32) -> (f32, f32, Vec2) {
    if step.length() > 0.05 {
        let v = step / dt.max(1e-3);
        (walked + step.length() / PACE, 0.0, heading.lerp(v, (dt * 12.0).min(1.0)))
    } else if paused + dt > PAUSE {
        (0.0, paused + dt, heading)
    } else {
        (walked, paused + dt, heading)
    }
}

/// Draws an 8-direction character from its walk sheet: walking, the frame for the way it goes (`walked` seconds in);
/// standing, the walk's first frame (feet together), since the still sprites are drawn a little differently. `shown` is
/// the still direction on screen ("" while walking).
#[allow(clippy::too_many_arguments)]
pub fn show(
    name: &str,
    dir: &'static str,
    walked: f32,
    shown: &mut &'static str,
    sprite: &mut Sprite,
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
    walk_layout: &mut Option<Handle<TextureAtlasLayout>>,
) {
    let walking = walked > 0.0;
    if !walking && *shown == dir && sprite.texture_atlas.is_some() {
        return;
    }
    let layout = walk_layout
        .get_or_insert_with(|| {
            layouts.add(TextureAtlasLayout::from_grid(UVec2::splat(32), WALK_FRAMES as u32, WALK_ROWS.len() as u32, None, None))
        })
        .clone();
    if sprite.texture_atlas.is_none() {
        sprite.image = asset_server.load(format!("{name}_walk.png"));
    }
    let row = WALK_ROWS.iter().position(|d| *d == dir).unwrap_or(0);
    let frame = if walking { (walked / FRAME) as usize % WALK_FRAMES } else { 0 };
    sprite.texture_atlas = Some(TextureAtlas { layout, index: row * WALK_FRAMES + frame });
    *shown = if walking { "" } else { dir };
}

/// Where Wren stands once you stop: at your side (the side Wren is on, else the other), on open ground, off
/// everyone's feet. `None`: no room, so Wren stays behind.
pub fn beside_you(me: Vec2, wren: Vec2, people: &[Vec2], open: impl Fn(Vec2) -> bool) -> Option<Vec2> {
    let side = if wren.x < me.x { -1.0 } else { 1.0 };
    [side, -side]
        .into_iter()
        .map(|sx| me + Vec2::new(sx * SIDE, 2.0))
        .find(|&p| open(p) && people.iter().all(|q| q.distance(p) >= KEEP_OFF))
}

/// Whether the spot a step behind you along your trail is so close to you that Wren would stand on you.
pub fn folds_back(trail: &VecDeque<Vec2>, me: Vec2) -> bool {
    behind(trail, GAP).is_some_and(|p| p.distance(me) < GAP / 2.0)
}

/// Where Wren goes: a step behind you along your trail, or further back while that spot is on someone's feet.
pub fn clear_of(trail: &VecDeque<Vec2>, people: &[Vec2]) -> Option<Vec2> {
    let free = |p: Vec2| people.iter().all(|q| q.distance(p) >= KEEP_OFF);
    (0..8).filter_map(|k| behind(trail, GAP + k as f32 * 6.0)).find(|&p| free(p)).or_else(|| behind(trail, GAP))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wren_keeps_a_step_behind_along_the_way_you_went() {
        // you walked east, then turned north: Wren is on the corner's east leg, not cutting across
        let trail = VecDeque::from([Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0), Vec2::new(10.0, 10.0)]);
        assert!(behind(&trail, 18.0).unwrap().distance(Vec2::new(2.0, 0.0)) < 1e-4);
        assert_eq!(behind(&trail, 50.0), Some(Vec2::ZERO));
        assert_eq!(direction(Vec2::new(0.0, -1.0)), "south");
    }

    #[test]
    fn wrens_walk_keeps_time_and_does_not_flicker() {
        // a 120 Hz phone: steps on alternate frames still read as one walk, not walk-stand-walk
        let dt = 1.0 / 120.0;
        let (mut walked, mut paused, mut heading) = (0.0, 0.0, Vec2::ZERO);
        for i in 0..120 {
            let step = if i % 2 == 0 { Vec2::new(PACE * 2.0 * dt, 0.0) } else { Vec2::ZERO };
            (walked, paused, heading) = stride(walked, paused, heading, step, dt);
            assert!(i == 0 || walked > 0.0, "Wren stopped walking at frame {i}");
        }
        // a second at your pace is ten frames of the walk, the same as yours
        assert!((walked / FRAME - 10.0).abs() < 0.5, "{}", walked / FRAME);
        assert_eq!(direction(heading), "east");
        // one stray frame the other way doesn't turn Wren round
        (_, _, heading) = stride(walked, paused, heading, Vec2::new(-0.5, 0.0), dt);
        assert_eq!(direction(heading), "east");
        // really stopping goes back to standing
        for _ in 0..30 {
            (walked, paused, heading) = stride(walked, paused, heading, Vec2::ZERO, dt);
        }
        assert_eq!(walked, 0.0);
    }

    #[test]
    fn wren_never_stops_on_someone() {
        // you walked east past the constable, close by: Wren drops back rather than stand on the constable's feet
        let trail: VecDeque<Vec2> = (0..=40).map(|x| Vec2::new(x as f32 * 2.0, 0.0)).collect();
        let constable = Vec2::new(62.0, 4.0);
        let at = clear_of(&trail, &[constable]).unwrap();
        assert!(at.distance(constable) >= KEEP_OFF, "Wren at {at} on the constable at {constable}");
        assert_eq!(clear_of(&trail, &[]), behind(&trail, GAP));
    }

    /// Stopped after walking up the screen, a step behind you is in front of you, where Wren's sprite would cover yours:
    /// Wren steps up beside you, clear of you and of others.
    #[test]
    fn wren_stands_beside_you_not_over_you() {
        let me = Vec2::new(100.0, 100.0);
        let behind = me - Vec2::new(0.0, GAP);
        let at = beside_you(me, behind, &[], |_| true).unwrap();
        assert!((at.x - me.x).abs() >= SIDE - 0.1 && (at.y - me.y).abs() < 4.0, "Wren at {at}, you at {me}");
        // someone on the side Wren would take: the other side
        let other = beside_you(me, me + Vec2::new(-5.0, -GAP), &[me + Vec2::new(-SIDE, 2.0)], |_| true).unwrap();
        assert!(other.x > me.x);
        // a wall on both sides: Wren stays where it was
        assert_eq!(beside_you(me, behind, &[], |_| false), None);
    }

    /// Turning back the way you came, Wren follows on from where Wren stands and never walks through you.
    #[test]
    fn wren_does_not_walk_through_you_when_you_turn_back() {
        let mut trail: VecDeque<Vec2> = (0..=20).map(|x| Vec2::new(x as f32 * 4.0, 0.0)).collect();
        let wren = behind(&trail, GAP).unwrap();
        // two steps back west
        trail.push_back(Vec2::new(76.0, 0.0));
        trail.push_back(Vec2::new(72.0, 0.0));
        let me = Vec2::new(72.0, 0.0);
        assert!(folds_back(&trail, me));
        let fresh = VecDeque::from([wren, me]);
        assert!(!folds_back(&fresh, me));
        assert!(behind(&fresh, GAP).unwrap().distance(me) >= GAP / 2.0);
        // walking straight on doesn't fold
        trail = (0..=20).map(|x| Vec2::new(x as f32 * 4.0, 0.0)).collect();
        assert!(!folds_back(&trail, Vec2::new(80.0, 0.0)));
    }

    #[test]
    fn the_walk_sheets_have_every_direction() {
        // tools/art/walks.py packs them; a missing row would show someone walking the wrong way
        for who in ["wren", "inspector"] {
            let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/textures/town/characters/");
            let png = std::fs::read(format!("{dir}{who}_walk.png")).unwrap();
            let size = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
            assert_eq!((size(16), size(20)), (32 * WALK_FRAMES as u32, 32 * WALK_ROWS.len() as u32), "{who}");
            for d in WALK_ROWS {
                assert!(std::path::Path::new(&format!("{dir}{who}_{d}.png")).exists(), "no standing sprite {who}_{d}");
            }
        }
    }
}
