//! Rain: streaks falling across the screen wherever it is out of doors, and over the title.

use crate::Mode;
use crate::map::{CurrentMap, get};
use crate::ui::{self, UiRoot, View};
use bevy::prelude::*;

const DROPS: usize = 90;
/// Pixels a second, down and to the left.
const SPEED: f32 = 330.0;
const SLANT: f32 = 0.22;

/// A streak: where it starts across the screen (0 to 1), and how fast it is.
#[derive(Component)]
struct Drop {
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
    for i in 0..DROPS {
        let h = (i as u32).wrapping_mul(2_654_435_761);
        let part = |shift: u32| ((h >> shift) % 1000) as f32 / 1000.0;
        let near = i % 3 == 0;
        commands.spawn((
            Drop { x: part(2), phase: part(9), pace: if near { 1.2 } else { 0.8 } + part(14) * 0.2 },
            Sprite::from_color(if near { ui::ICE } else { ui::SKY }.with_alpha(if near { 0.45 } else { 0.4 }), Vec2::new(1.0, if near { 9.0 } else { 6.0 })),
            Transform::from_xyz(0.0, 0.0, -5.0),
            Visibility::Hidden,
            ChildOf(*root),
        ));
    }
}

/// Whether it rains on what is on screen, and how deep: in front of the map, or of the title's backdrop.
fn raining(mode: &Mode, map: &str) -> Option<f32> {
    match mode {
        Mode::Title => Some(40.5),
        Mode::Explore | Mode::Talk => (map != "gallery" && get(map).dark.is_some()).then_some(-5.0),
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
        let Some(z) = depth else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        vis.set_if_neq(Visibility::Inherited);
        let height = view.h + 20.0;
        let down = (d.phase * height + time.elapsed_secs() * SPEED * d.pace) % height;
        let x = (d.x * (view.w + height * SLANT) - down * SLANT).rem_euclid(view.w);
        t.translation = Vec3::new((view.left() + x).round(), (view.top() + 10.0 - down).round(), z);
    }
}
