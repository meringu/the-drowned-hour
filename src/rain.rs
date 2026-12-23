//! Rain: streaks falling across the screen wherever it is out of doors, and over the title.

use crate::Mode;
use crate::map::{CurrentMap, get};
use crate::ui::{self, UiRoot, View};
use bevy::prelude::*;

const DROPS: usize = 90;
/// Pixels a second, down and to the left.
const SPEED: f32 = 330.0;
const SLANT: f32 = 0.22;

/// In front of the title's backdrop, and in front of the map but behind the interface. Each has drops of its own: a drop that
/// changed its depth could be drawn at the old one.
const OVER_TITLE: f32 = 40.5;
const OVER_MAP: f32 = -5.0;

/// A streak: where it starts across the screen (0 to 1), and how fast it is.
#[derive(Component)]
struct Drop {
    depth: f32,
    x: f32,
    phase: f32,
    pace: f32,
}

pub struct RainPlugin;

impl Plugin for RainPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, setup).add_systems(Update, fall);
    }
}

fn setup(mut commands: Commands, root: Single<Entity, With<UiRoot>>) {
    for (i, depth) in [OVER_TITLE, OVER_MAP].into_iter().flat_map(|z| (0..DROPS).map(move |i| (i, z))) {
        let h = (i as u32).wrapping_mul(2_654_435_761);
        let part = |shift: u32| ((h >> shift) % 1000) as f32 / 1000.0;
        let near = i % 3 == 0;
        commands.spawn((
            Drop { depth, x: part(2), phase: part(9), pace: if near { 1.2 } else { 0.8 } + part(14) * 0.2 },
            Sprite::from_color(if near { ui::ICE } else { ui::SKY }.with_alpha(if near { 0.45 } else { 0.4 }), Vec2::new(1.0, if near { 9.0 } else { 6.0 })),
            Transform::from_xyz(0.0, 0.0, depth),
            Visibility::Hidden,
            ChildOf(*root),
        ));
    }
}

/// Whether it rains on what is on screen, and how deep: in front of the map, or of the title's backdrop.
fn raining(mode: &Mode, map: &str) -> Option<f32> {
    match mode {
        Mode::Title => Some(OVER_TITLE),
        Mode::Explore | Mode::Talk => (map != "gallery" && get(map).dark.is_some()).then_some(OVER_MAP),
        _ => None,
    }
}

fn fall(
    time: Res<Time>,
    mode: Res<State<Mode>>,
    current: Res<CurrentMap>,
    view: Res<View>,
    mut drops: Query<(&Drop, &mut Transform, &mut Visibility)>,
) {
    let depth = raining(mode.get(), &current.name);
    for (d, mut t, mut vis) in &mut drops {
        if depth != Some(d.depth) {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        }
        vis.set_if_neq(Visibility::Inherited);
        let height = view.h + 20.0;
        let down = (d.phase * height + time.elapsed_secs() * SPEED * d.pace) % height;
        let x = (d.x * (view.w + height * SLANT) - down * SLANT).rem_euclid(view.w);
        t.translation = Vec3::new((view.left() + x).round(), (view.top() + 10.0 - down).round(), d.depth);
    }
}
