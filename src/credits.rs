//! The end of the story: the ending's picture, a few last lines and the credits rolling up over it, then a button
//! back to the title. The saved game goes on with the next hour, so Continue can try another ending.

use crate::Mode;
use crate::font::{self, Font};
use crate::keys::{Keys, Using};
use crate::player::PointerInput;
use crate::screen::GameCamera;
use crate::story::{ENDINGS, Story};
use crate::ui::{self, Hit, UiRoot, View};
use bevy::prelude::*;

/// Which ending is being shown (one of `ENDINGS`).
#[derive(Resource, Default)]
pub struct Ending(pub &'static str);

/// How fast the words climb, in interface pixels a second.
const SPEED: f32 = 14.0;
const BUTTON: Vec2 = Vec2::new(130.0, 22.0);
/// The size cut-ins are drawn at.
const PICTURE: Vec2 = Vec2::new(480.0, 270.0);

#[derive(Resource, Default)]
struct Roll {
    /// How far the words have climbed.
    up: f32,
    /// How far they go: the last line in the middle of the screen.
    end: f32,
    /// What it was drawn for.
    seen: Option<(View, bool, bool)>,
    /// The mouse is over the button.
    hover: bool,
    button: Option<Hit>,
}

#[derive(Component)]
struct CreditsView;

/// What holds the words, moved up as they roll.
#[derive(Component)]
struct Words;

pub struct CreditsPlugin;

impl Plugin for CreditsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Ending>()
            .init_resource::<Roll>()
            .add_systems(OnEnter(Mode::Credits), |mut roll: ResMut<Roll>| *roll = Roll::default())
            .add_systems(Update, (draw, roll, input).chain().run_if(in_state(Mode::Credits)))
            .add_systems(OnExit(Mode::Credits), clear);
    }
}

/// The picture behind an ending's credits.
fn picture(ending: &str) -> &'static str {
    ENDINGS.iter().find(|e| e.0 == ending).map_or("textures/ui/title.png", |e| e.1)
}

/// The words, top to bottom; an empty one is a gap.
pub fn words(story: &Story, ending: &str) -> Vec<(String, Color)> {
    let last = ENDINGS.iter().find(|e| e.0 == ending).map_or([""; 2], |e| e.2);
    let seen = |id: &str| story.knows(&format!("seen_{id}"));
    let mut out: Vec<(String, Color)> = last.iter().map(|l| (l.to_string(), ui::BONE)).collect();
    let gap = || (String::new(), ui::BONE);
    out.push(gap());
    out.push(gap());
    out.push(("THE DROWNED HOUR".into(), ui::GOLD));
    out.push(gap());
    for l in ["Pictures made with PixelLab", "Built with Bevy, on the engine of Beyond the Wyrmwood"] {
        out.push((l.into(), ui::BONE));
    }
    out.push(gap());
    out.push(("Thank you for playing.".into(), ui::BONE));
    out.push(gap());
    out.push(gap());
    let hours = story.hour;
    out.push((format!("Hours it took: {hours}"), ui::BONE));
    out.push((format!("Endings seen: {} of {}", ENDINGS.iter().filter(|e| seen(e.0)).count(), ENDINGS.len()), ui::GOLD));
    out.extend(ENDINGS.iter().filter(|e| !seen(e.0)).map(|e| (e.3.to_string(), ui::ASH)));
    out.push(gap());
    out.push(("The end".into(), ui::GOLD));
    out
}

/// The middle of the button back to the title, for the playthrough test.
#[cfg(test)]
pub fn button(v: &View) -> Vec2 {
    Vec2::new(0.0, v.bottom() + BUTTON.y / 2.0 + 10.0)
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    mut roll: ResMut<Roll>,
    ending: Res<Ending>,
    story: Res<Story>,
    font: Res<Font>,
    view: Res<View>,
    using: Res<Using>,
    assets: Res<AssetServer>,
    root: Single<Entity, With<UiRoot>>,
    old: Query<Entity, With<CreditsView>>,
) {
    let now = Some((*view, using.keys(), roll.hover));
    if roll.seen == now {
        return;
    }
    roll.seen = now;
    for e in &old {
        commands.entity(e).despawn();
    }
    let v = *view;
    let holder = commands.spawn((CreditsView, Transform::from_xyz(0.0, 0.0, 40.0), Visibility::default(), ChildOf(*root))).id();
    let full = Vec2::new(v.w + 2.0, v.h + 2.0);
    let path = picture(ending.0);
    let drawn = if path.ends_with("title.png") { Vec2::new(640.0, 320.0) } else { PICTURE };
    commands.spawn((Sprite::from_color(ui::INK, full), Transform::from_xyz(0.0, 0.0, -0.2), ChildOf(holder)));
    commands.spawn((
        Sprite { image: assets.load(path), custom_size: Some(drawn * (v.w / drawn.x).max(v.h / drawn.y)), ..default() },
        Transform::from_xyz(0.0, 0.0, -0.1),
        ChildOf(holder),
    ));
    // dimmed, so the words read
    commands.spawn((Sprite::from_color(ui::INK.with_alpha(0.76), full), ChildOf(holder)));
    let list = commands.spawn((Words, Transform::from_xyz(0.0, roll.up.round(), 0.5), Visibility::default(), ChildOf(holder))).id();
    let wide = (v.w - 24.0).min(300.0);
    // the first line starts in the middle of the screen, so the ending's own words are read straight away
    let mut y = 20.0;
    for (text, color) in words(&story, ending.0) {
        for l in font::wrap(&text, wide) {
            font.spawn(&mut commands, list, &l, Vec2::new(-(font::width(&l) / 2.0).round(), y), color, None);
            y -= font::line();
        }
        y -= if text.is_empty() { font::line() } else { 4.0 };
    }
    roll.end = -y;
    let hit = Hit { at: Vec2::new(-BUTTON.x / 2.0, v.bottom() + BUTTON.y + 10.0), size: BUTTON };
    roll.button = Some(hit);
    if roll.up >= roll.end {
        ui::button(&mut commands, &font, holder, hit, "Back to the title", ui::BONE);
        if using.keys() || roll.hover {
            ui::cursor(&mut commands, holder, hit, 3.0);
        }
    }
}

fn roll(time: Res<Time>, mut roll: ResMut<Roll>, mut words: Query<&mut Transform, With<Words>>) {
    if roll.up >= roll.end {
        return;
    }
    roll.up = (roll.up + SPEED * time.delta_secs()).min(roll.end);
    if roll.up >= roll.end {
        roll.seen = None; // drawn again, with the button
    }
    for mut t in &mut words {
        t.translation.y = roll.up.round();
    }
}

/// A tap rolls to the end; once there, the button (or a key) goes back to the title.
fn input(
    pointer: PointerInput,
    camera: Single<&Camera, With<GameCamera>>,
    keys: Keys,
    using: Res<Using>,
    view: Res<View>,
    mut roll: ResMut<Roll>,
    mut mode: ResMut<NextState<Mode>>,
) {
    let tap = ui::tapped(&pointer, &camera, &view);
    let over = ui::hovered(&pointer, *using, &camera, &view).is_some_and(|p| roll.button.is_some_and(|b| b.contains(p)));
    roll.hover = over;
    let key = keys.act();
    if tap.is_none() && !key {
        return;
    }
    if roll.up < roll.end {
        roll.up = roll.end;
        roll.seen = None;
    } else if key || tap.is_some_and(|p| roll.button.is_some_and(|b| b.contains(p))) {
        mode.set(Mode::Title);
    }
}

fn clear(mut commands: Commands, old: Query<Entity, With<CreditsView>>) {
    for e in &old {
        commands.entity(e).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every ending has its picture and its own last words, and what is left to find is hinted at until it has been seen.
    #[test]
    fn every_ending_has_its_credits() {
        for (id, _, _, hint) in ENDINGS {
            assert!(std::path::Path::new("assets").join(picture(id)).exists(), "{id} has no picture");
            let mut story = Story::default();
            assert!(words(&story, id).iter().any(|(l, _)| l == hint));
            story.ever.insert(format!("seen_{id}"));
            let now = words(&story, id);
            assert!(!now.iter().any(|(l, _)| l == hint) && now.iter().any(|(l, _)| l == "Endings seen: 1 of 3"));
        }
    }
}
