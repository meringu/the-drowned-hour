//! The title screen: the town under its dam, in the rain, with the name of the game, Continue (when there is a saved game)
//! and New game. Starting a new game over a saved one asks first. The backdrop is tools/art/title.py.

use crate::Mode;
use crate::font::{self, Font};
use crate::keys::{Keys, Using};
use crate::map::GoTo;
use crate::player::PointerInput;
use crate::screen::GameCamera;
use crate::story::Story;
use crate::talk::StartTalk;
use crate::ui::{self, Hit, UiRoot, View};
use bevy::{prelude::*, sprite::Anchor};

/// The backdrop's size; it stands on the bottom of the screen and the top of the sky is cut to fit.
const BACKDROP: Vec2 = Vec2::new(640.0, 320.0);
/// Held upright the screen shows a narrow slice of the backdrop: centre it on the clock tower.
const UPRIGHT_FOCUS: f32 = 176.0;
/// The logo's height (assets/textures/ui/logo.png).
const LOGO_HEIGHT: f32 = 68.0;
const BUTTON: Vec2 = Vec2::new(112.0, 22.0);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Choice {
    Continue,
    New,
    /// New game, confirmed: the saved one is lost.
    StartOver,
    Back,
}

#[derive(Resource, Default)]
pub struct Title {
    has_save: bool,
    confirming: bool,
    /// The button the action key presses.
    cursor: usize,
    /// The button the mouse is over.
    hover: Option<usize>,
    buttons: Vec<(Hit, Choice)>,
    dirty: bool,
    /// Files preloaded so far, of how many (src/preload.rs); the buttons wait for all of them.
    loaded: (usize, usize),
}

impl Title {
    fn ready(&self) -> bool {
        self.loaded.0 >= self.loaded.1
    }

    /// The middle of the button that says `label`, if it is on screen (the playthrough test taps it).
    #[cfg(test)]
    pub fn button(&self, label: &str) -> Option<Vec2> {
        let choice = self.choices().into_iter().find(|(_, l)| *l == label)?.0;
        let (hit, _) = self.buttons.iter().find(|(_, c)| *c == choice)?;
        Some(hit.at + Vec2::new(hit.size.x, -hit.size.y) / 2.0)
    }

    /// How far down the cursor has to go for the button that says `label`.
    #[cfg(test)]
    pub fn steps_to(&self, label: &str) -> Option<i32> {
        self.button(label)?;
        Some(self.choices().iter().position(|(_, l)| *l == label)? as i32 - self.cursor as i32)
    }

    /// The button the mouse is over.
    #[cfg(test)]
    pub fn hovered(&self) -> Option<usize> {
        self.hover
    }

    /// The choices on screen.
    fn choices(&self) -> Vec<(Choice, &'static str)> {
        if !self.ready() {
            vec![]
        } else if self.confirming {
            vec![(Choice::StartOver, "Start over"), (Choice::Back, "Back")]
        } else if self.has_save {
            vec![(Choice::Continue, "Continue"), (Choice::New, "New game")]
        } else {
            vec![(Choice::New, "New game")]
        }
    }
}

#[derive(Component)]
struct TitleView;

pub struct TitlePlugin;

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Title { has_save: crate::save::has_save(), dirty: true, loaded: (0, 1), ..default() })
            .add_systems(Update, (track, draw, input).chain().run_if(in_state(Mode::Title)))
            .add_systems(OnEnter(Mode::Title), back)
            .add_systems(OnExit(Mode::Title), clear);
    }
}

/// Back here after the credits: there is a saved game now.
fn back(mut title: ResMut<Title>) {
    title.has_save = crate::save::has_save();
    title.confirming = false;
    title.cursor = 0;
    title.dirty = true;
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    mut title: ResMut<Title>,
    font: Res<Font>,
    view: Res<View>,
    asset_server: Res<AssetServer>,
    root: Single<Entity, With<UiRoot>>,
    old: Query<Entity, With<TitleView>>,
    using: Res<Using>,
    mut last: Local<Option<(View, bool)>>,
) {
    let now = Some((*view, using.keys()));
    if *last != now {
        *last = now;
        title.dirty = true;
    }
    if !title.dirty {
        return;
    }
    title.dirty = false;
    for e in &old {
        commands.entity(e).despawn();
    }
    let v = *view;
    let holder = commands
        .spawn((TitleView, Transform::from_xyz(0.0, 0.0, 40.0), Visibility::default(), ChildOf(*root)))
        .id();
    // ink behind, for screens wider than the backdrop; the backdrop on the bottom edge
    commands.spawn((
        Sprite::from_color(ui::INK, Vec2::new(v.w + 2.0, v.h + 2.0)),
        Transform::from_xyz(0.0, 0.0, -0.1),
        ChildOf(holder),
    ));
    let bottom = v.bottom();
    let slack = ((BACKDROP.x - v.w) / 2.0).max(0.0);
    let shift = if v.h > v.w { (BACKDROP.x / 2.0 - UPRIGHT_FOCUS).clamp(-slack, slack).round() } else { 0.0 };
    commands.spawn((
        Sprite::from_image(asset_server.load("textures/ui/title.png")),
        Anchor::BOTTOM_CENTER,
        Transform::from_xyz(shift, bottom, 0.0),
        ChildOf(holder),
    ));
    // the name: a logo drawn by tools/art/title.py
    // in the backdrop's sky, however much screen is above it (a phone held upright has plenty)
    let mut y = (v.top() - 14.0).min(bottom + BACKDROP.y - 24.0);
    commands.spawn((
        Sprite::from_image(asset_server.load("textures/ui/logo.png")),
        Anchor::TOP_CENTER,
        Transform::from_xyz(0.0, y, 1.0),
        ChildOf(holder),
    ));
    y -= LOGO_HEIGHT + 16.0;

    if title.confirming {
        let w = 220.0;
        let p = ui::panel(&mut commands, holder, Vec2::new(-w / 2.0, y + 4.0), Vec2::new(w, 28.0), 2.0);
        for (k, l) in font::wrap("Start a new game? The saved one will be lost.", w - 12.0).iter().enumerate() {
            font.spawn(&mut commands, p, l, Vec2::new(6.0, -4.0 - k as f32 * font::line()), ui::BONE, None);
        }
        y -= 34.0;
    }
    title.buttons.clear();
    if !title.ready() {
        // loading: a bar where the buttons will be
        let (done, total) = title.loaded;
        let w = BUTTON.x;
        let p = ui::panel(&mut commands, holder, Vec2::new(-w / 2.0, y), Vec2::new(w, 22.0), 2.0);
        font.spawn(&mut commands, p, "Loading...", Vec2::new(6.0, -3.0), ui::ASH, None);
        ui::bar(&mut commands, p, Vec2::new(6.0, -14.0), w - 12.0, done as f32 / total.max(1) as f32, ui::GOLD);
        return;
    }
    for (i, (choice, label)) in title.choices().into_iter().enumerate() {
        let hit = Hit { at: Vec2::new(-BUTTON.x / 2.0, y), size: BUTTON };
        ui::button(&mut commands, &font, holder, hit, label, ui::BONE);
        if using.keys() && i == title.cursor || title.hover == Some(i) {
            ui::cursor(&mut commands, holder, hit, 3.0);
        }
        title.buttons.push((hit, choice));
        y -= BUTTON.y + 6.0;
    }
}

#[allow(clippy::too_many_arguments)]
fn input(
    pointer: PointerInput,
    camera: Single<&Camera, With<GameCamera>>,
    keys: Keys,
    using: Res<Using>,
    view: Res<View>,
    mut title: ResMut<Title>,
    mut story: ResMut<Story>,
    mut talk: ResMut<StartTalk>,
    mut goto: MessageWriter<GoTo>,
    mut mode: ResMut<NextState<Mode>>,
    mut save: ResMut<crate::save::Save>,
) {
    let tapped = ui::tapped(&pointer, &camera, &view)
        .and_then(|p| title.buttons.iter().find(|(h, _)| h.contains(p)).map(|(_, c)| *c));
    let over = ui::hovered(&pointer, *using, &camera, &view).and_then(|p| title.buttons.iter().position(|(h, _)| h.contains(p)));
    if over != title.hover {
        title.hover = over;
        title.dirty = true;
    }
    let choices = title.choices();
    let step = keys.step();
    if !choices.is_empty() && step != IVec2::ZERO {
        title.cursor = (title.cursor as i32 + step.x - step.y).rem_euclid(choices.len() as i32) as usize;
        title.dirty = true;
    }
    let key = if keys.act() {
        choices.get(title.cursor).map(|(c, _)| *c)
    } else {
        (keys.just(KeyCode::Escape) && title.confirming).then_some(Choice::Back)
    };
    let Some(choice) = tapped.or(key) else {
        return;
    };
    match choice {
        Choice::New if title.has_save => {
            title.confirming = true;
            title.cursor = 1; // on Back: a second press of the key mustn't lose a game
            title.dirty = true;
            return;
        }
        Choice::Back => {
            title.confirming = false;
            title.cursor = 0;
            title.dirty = true;
            return;
        }
        Choice::New | Choice::StartOver => {
            // from the very beginning: the first map, its spawn; going there saves over the old game
            *story = Story::default();
            save.keep = false;
            let map = story.map.clone();
            goto.write(GoTo { feet: Vec2::from_array(crate::map::get(&map).spawn), map });
        }
        Choice::Continue => {}
    }
    // the bus, if the hour has only just begun; talking takes it from here
    let steps = story.resume();
    if steps.is_empty() {
        mode.set(Mode::Explore);
    } else {
        talk.0.extend(steps);
    }
}

/// Follow the preloading; redraw when more is in.
fn track(preload: Res<crate::preload::Preload>, assets: Res<AssetServer>, mut title: ResMut<Title>) {
    let p = preload.progress(&assets);
    if p != title.loaded {
        title.loaded = p;
        title.dirty = true;
    }
}

fn clear(mut commands: Commands, old: Query<Entity, With<TitleView>>) {
    for e in &old {
        commands.entity(e).despawn();
    }
}
