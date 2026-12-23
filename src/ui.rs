//! The interface, drawn in virtual pixels on top of the world: panels, buttons, the clock and short
//! notes. Everything hangs off one entity that follows the camera, laid out from the visible area's edges.

use crate::font::{self, Font};
use crate::keys::{Keys, Using};
use crate::player::PointerInput;
use crate::screen::GameCamera;
use crate::story::Story;
use bevy::{camera::ScalingMode, prelude::*, sprite::Anchor};

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::srgb_u8(r, g, b)
}
pub const INK: Color = rgb(0x14, 0x10, 0x1a);
pub const SLATE: Color = rgb(0x4a, 0x44, 0x58);
pub const STONE: Color = rgb(0x7a, 0x74, 0x88);
pub const ASH: Color = rgb(0xb3, 0xad, 0xb8);
pub const BONE: Color = rgb(0xf2, 0xed, 0xe4);
pub const GOLD: Color = rgb(0xf7, 0xd6, 0x5a);
pub const AMBER: Color = rgb(0xf3, 0x9a, 0x4a);
pub const FLAME: Color = rgb(0xe0, 0x57, 0x3d);
pub const GRASS: Color = rgb(0x86, 0xb4, 0x43);
pub const SKY: Color = rgb(0x3f, 0x7f, 0xc4);
pub const ICE: Color = rgb(0x6c, 0xc0, 0xe5);

/// Room the page's full-screen button takes in the top-right corner (44 CSS px and its margin: 32 to 40 virtual px on a phone).
pub const FULLSCREEN_BUTTON: f32 = 40.0;

/// The visible area in virtual pixels.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct View {
    pub w: f32,
    pub h: f32,
}

impl View {
    pub fn left(&self) -> f32 {
        -(self.w / 2.0).floor()
    }
    pub fn top(&self) -> f32 {
        (self.h / 2.0).floor()
    }
    pub fn bottom(&self) -> f32 {
        self.top() - self.h.floor()
    }
    pub fn right(&self) -> f32 {
        self.left() + self.w.floor()
    }
}

/// The interface's root, a child of the camera: (0, 0) is the middle of the screen, y up.
#[derive(Component)]
pub struct UiRoot;

/// The clock and the buttons, rebuilt when they change.
#[derive(Component)]
struct HudView;

/// What the buttons under the map do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Button {
    Notebook,
    Wait,
    /// Talk to Wren, who is with you.
    Wren,
}

/// The buttons on screen while you walk about.
#[derive(Resource, Default)]
pub struct Hud(pub Vec<(Hit, Button)>);

impl Hud {
    /// The button at a point of the interface.
    pub fn button_at(&self, p: Vec2) -> Option<Button> {
        self.0.iter().find(|(h, _)| h.contains(p)).map(|(_, b)| *b)
    }
}

/// A short note at the top of the screen ("Notebook: The note").
#[derive(Component)]
struct Note {
    left: f32,
    slot: f32,
    rise: f32,
}

#[derive(Message)]
pub struct ShowNote(pub String);

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(View { w: 480.0, h: 270.0 })
            .init_resource::<Hud>()
            .add_message::<ShowNote>()
            .add_systems(PostUpdate, view.after(crate::screen::FitCamera))
            .add_systems(Update, (press.run_if(in_state(crate::Mode::Explore)), hud, notes).chain());
    }
}

fn view(projection: Single<&Projection, With<GameCamera>>, mut view: ResMut<View>) {
    if let Projection::Orthographic(o) = *projection
        && let ScalingMode::Fixed { width, height } = o.scaling_mode
    {
        let v = View {
            w: width,
            h: height,
        };
        if *view != v {
            *view = v;
        }
    }
}

/// Spawn a panel (a bone border round an ink fill) under `parent`, top-left at `at`.
pub fn panel(commands: &mut Commands, parent: Entity, at: Vec2, size: Vec2, z: f32) -> Entity {
    panel_edged(commands, parent, at, size, z, BONE)
}

/// A panel with its own edge colour (dim for a button that can't be used).
pub fn panel_edged(commands: &mut Commands, parent: Entity, at: Vec2, size: Vec2, z: f32, edge: Color) -> Entity {
    let p = commands
        .spawn((
            Transform::from_translation(at.round().extend(z)),
            Visibility::default(),
            ChildOf(parent),
        ))
        .id();
    commands.spawn((
        Sprite::from_color(edge, size.round()),
        Anchor::TOP_LEFT,
        Transform::default(),
        ChildOf(p),
    ));
    commands.spawn((
        Sprite::from_color(INK, size.round() - 2.0),
        Anchor::TOP_LEFT,
        Transform::from_xyz(1.0, -1.0, 0.05),
        ChildOf(p),
    ));
    p
}

/// A filled bar (health, stagger) of `width` pixels, `fill` of it lit.
pub fn bar(commands: &mut Commands, parent: Entity, at: Vec2, width: f32, fill: f32, color: Color) {
    commands.spawn((
        Sprite::from_color(INK, Vec2::new(width + 2.0, 4.0)),
        Anchor::TOP_LEFT,
        Transform::from_translation(at.round().extend(0.3)),
        ChildOf(parent),
    ));
    commands.spawn((
        Sprite::from_color(SLATE, Vec2::new(width, 2.0)),
        Anchor::TOP_LEFT,
        Transform::from_translation((at.round() + Vec2::new(1.0, -1.0)).extend(0.35)),
        ChildOf(parent),
    ));
    let lit = (width * fill.clamp(0.0, 1.0)).round();
    if lit > 0.0 {
        commands.spawn((
            Sprite::from_color(color, Vec2::new(lit, 2.0)),
            Anchor::TOP_LEFT,
            Transform::from_translation((at.round() + Vec2::new(1.0, -1.0)).extend(0.4)),
            ChildOf(parent),
        ));
    }
}

/// Where the pointer went down this frame, in the interface's space.
pub fn tapped(input: &PointerInput, camera: &Camera, view: &View) -> Option<Vec2> {
    let (point, just) = input.held()?;
    if !just {
        return None;
    }
    to_view(point, camera, view)
}

/// Where the mouse is, in the interface's space, while a mouse is what is being used.
pub fn hovered(input: &PointerInput, using: Using, camera: &Camera, view: &View) -> Option<Vec2> {
    if using != Using::Mouse {
        return None;
    }
    to_view(input.over()?, camera, view)
}

/// A point of the window (logical pixels) in the interface's space.
pub fn to_view(point: Vec2, camera: &Camera, view: &View) -> Option<Vec2> {
    let rect = camera.logical_viewport_rect()?;
    let frac = (point - rect.min) / rect.size();
    Some(Vec2::new(
        view.left() + frac.x * view.w,
        view.top() - frac.y * view.h,
    ))
}

/// A tappable area of the interface.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub at: Vec2,
    pub size: Vec2,
}

impl Hit {
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.at.x && p.x <= self.at.x + self.size.x && p.y <= self.at.y && p.y >= self.at.y - self.size.y
    }
}

/// A button: a panel with a label, centred.
pub fn button(
    commands: &mut Commands,
    font: &Font,
    parent: Entity,
    hit: Hit,
    label: &str,
    color: Color,
) -> Entity {
    // above whatever the parent holds at z 0 (a backdrop), and dim-edged when the label is
    let edge = if color == BONE { BONE } else { SLATE };
    let p = panel_edged(commands, parent, hit.at, hit.size, 2.0, edge);
    let tw = font::width(label);
    let at = Vec2::new(
        ((hit.size.x - tw) / 2.0).floor(),
        -((hit.size.y - 7.0) / 2.0).floor(),
    );
    font.spawn(commands, p, label, at, color, None);
    p
}

/// The keyboard's cursor, and what the mouse is over: a gold frame round what the action key or a click picks.
pub fn cursor(commands: &mut Commands, parent: Entity, hit: Hit, z: f32) {
    const THICK: f32 = 2.0;
    let (at, size) = (hit.at.round() + Vec2::new(-THICK, THICK), hit.size.round() + 2.0 * THICK);
    for (offset, strip) in [
        (Vec2::ZERO, Vec2::new(size.x, THICK)),
        (Vec2::new(0.0, THICK - size.y), Vec2::new(size.x, THICK)),
        (Vec2::ZERO, Vec2::new(THICK, size.y)),
        (Vec2::new(size.x - THICK, 0.0), Vec2::new(THICK, size.y)),
    ] {
        commands.spawn((
            Sprite::from_color(GOLD, strip),
            Anchor::TOP_LEFT,
            Transform::from_translation((at + offset).extend(z)),
            ChildOf(parent),
        ));
    }
}

/// What a map is called beside the clock.
pub fn place(map: &str) -> &'static str {
    match map {
        "square" => "The square",
        "lane" => "Church Lane",
        "inn" => "The inn",
        "post" => "The post office",
        "police" => "The police station",
        "tower" => "The clock tower",
        "surgery" => "The surgery",
        "bedroom" => "Upstairs",
        "yard" => "The mill",
        "office" => "The mill office",
        "bank" => "The bank walk",
        "foot" => "Below the dam",
        "cottage" => "The keeper's cottage",
        "gallery" => "Inside the dam",
        "top" => "On top of the dam",
        _ => "",
    }
}

const HUD_BUTTON: f32 = 24.0;

/// The buttons for now, from the bottom right corner leftwards.
fn hud_buttons(story: &Story, view: &View, keys: bool) -> Vec<(Hit, Button, String)> {
    if story.first_hour() {
        return vec![];
    }
    let mut out = vec![];
    let mut right = view.right() - 6.0;
    let mut add = |button, label: &str, key: &str| {
        let label = if keys { format!("{label}: {key}") } else { label.to_string() };
        let w = font::width(&label) + 18.0;
        out.push((Hit { at: Vec2::new(right - w, view.bottom() + 6.0 + HUD_BUTTON), size: Vec2::new(w, HUD_BUTTON) }, button, label));
        right -= w + 5.0;
    };
    add(Button::Notebook, "Notebook", "N");
    add(Button::Wait, "Wait", "C");
    if story.along(&story.map) {
        add(Button::Wren, "Wren", "T");
    }
    out
}

/// What the clock and the buttons show; they're redrawn when this changes.
type HudKey = (String, String, View, bool, bool, bool, bool, u32);

#[allow(clippy::too_many_arguments)]
fn hud(
    mut commands: Commands,
    font: Res<Font>,
    story: Res<Story>,
    view: Res<View>,
    using: Res<Using>,
    root: Single<Entity, With<UiRoot>>,
    old: Query<Entity, With<HudView>>,
    mode: Res<State<crate::Mode>>,
    mut last: Local<Option<HudKey>>,
    mut buttons: ResMut<Hud>,
) {
    use crate::Mode;
    let exploring = *mode.get() == Mode::Explore;
    let clock = matches!(mode.get(), Mode::Explore | Mode::Talk);
    let fresh = !story.fresh.is_empty();
    let key = (story.time(), story.map.clone(), *view, exploring, clock, fresh, using.keys(), story.hour + 1000 * story.along(&story.map) as u32);
    if last.as_ref() == Some(&key) {
        return;
    }
    *last = Some(key);
    for e in &old {
        commands.entity(e).despawn();
    }
    buttons.0.clear();
    if !clock {
        return;
    }
    // over a full-screen picture too: the time still counts
    let hud = commands.spawn((HudView, Transform::from_xyz(0.0, 0.0, -2.0), Visibility::default(), ChildOf(*root))).id();
    let at = Vec2::new(view.left() + 5.0, view.top() - 5.0);
    let (time, place) = (story.time(), place(&story.map));
    commands.spawn((
        Sprite::from_color(INK.with_alpha(0.75), Vec2::new(font::width(&time) + font::width(place) + 18.0, 14.0)),
        Anchor::TOP_LEFT,
        Transform::from_xyz(at.x - 4.0, at.y + 3.0, -0.1),
        ChildOf(hud),
    ));
    let late = story.now > crate::story::LAST_CHANCE;
    font.spawn_shadowed(&mut commands, hud, &time, at, if late { FLAME } else { GOLD });
    font.spawn_shadowed(&mut commands, hud, place, at + Vec2::new(font::width(&time) + 8.0, 0.0), BONE);
    if !exploring {
        return;
    }
    for (hit, what, label) in hud_buttons(&story, &view, using.keys()) {
        let color = if what == Button::Notebook && fresh { GOLD } else { BONE };
        let b = button(&mut commands, &font, hud, hit, &label, BONE);
        if color == GOLD {
            // something new in it
            commands.spawn((Sprite::from_color(GOLD, Vec2::splat(4.0)), Transform::from_xyz(hit.size.x - 5.0, -5.0, 0.5), ChildOf(b)));
        }
        buttons.0.push((hit, what));
    }
}

/// The buttons under the map, by tap or key.
#[allow(clippy::too_many_arguments)]
fn press(
    pointer: PointerInput,
    camera: Single<&Camera, With<GameCamera>>,
    keys: Keys,
    view: Res<View>,
    hud: Res<Hud>,
    story: Res<Story>,
    mut talk: ResMut<crate::talk::StartTalk>,
    mut mode: ResMut<NextState<crate::Mode>>,
) {
    if story.first_hour() || !talk.0.is_empty() {
        return;
    }
    let key = [(KeyCode::KeyN, Button::Notebook), (KeyCode::KeyC, Button::Wait), (KeyCode::KeyT, Button::Wren)]
        .into_iter()
        .find_map(|(k, b)| keys.just(k).then_some(b));
    match tapped(&pointer, &camera, &view).and_then(|p| hud.button_at(p)).or(key) {
        Some(Button::Notebook) => mode.set(crate::Mode::Notebook),
        Some(Button::Wait) => talk.0.extend(story.wait()),
        Some(Button::Wren) if story.along(&story.map) => talk.0.extend(story.talk("wren")),
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn notes(
    mut commands: Commands,
    mut show: MessageReader<ShowNote>,
    mut waiting: Local<std::collections::VecDeque<String>>,
    time: Res<Time>,
    font: Res<Font>,
    view: Res<View>,
    root: Single<Entity, With<UiRoot>>,
    mut q: Query<(Entity, &mut Note, &mut Transform)>,
) {
    let top = view.top() - 20.0; // under the clock
    let mut showing = 0;
    for (e, mut note, mut t) in &mut q {
        note.left -= time.delta_secs();
        if note.left <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        showing += 1;
        if note.left < 0.4 {
            note.rise += 1.0;
        }
        t.translation.y = top - note.slot * 18.0 + note.rise;
    }
    // notes queue up: one is shown at a time, the next when it
    // has gone, each a little shorter when several are waiting
    waiting.extend(show.read().map(|ShowNote(text)| text.clone()));
    if showing == 0
        && let Some(text) = waiting.pop_front()
    {
        let w = font::width(&text) + 12.0;
        let p = panel(&mut commands, *root, Vec2::new(-(w / 2.0).floor(), top), Vec2::new(w, 15.0), 5.0);
        let left = if waiting.is_empty() { 2.2 } else { 1.4 };
        commands.entity(p).insert(Note { left, slot: 0.0, rise: 0.0 });
        font.spawn(&mut commands, p, &text, Vec2::new(6.0, -4.0), GOLD, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The clock clears the page's full-screen button and the buttons fit, held either way up.
    #[test]
    fn the_hud_fits_the_screen() {
        for view in [View { w: 236.0, h: 566.0 }, View { w: 566.0, h: 236.0 }, View { w: 480.0, h: 270.0 }] {
            for map in crate::map::MAP_NAMES {
                assert!(!place(map).is_empty(), "{map} has no name");
                assert!(font::width("11:00") + 22.0 + font::width(place(map)) < view.w - FULLSCREEN_BUTTON, "{map}");
            }
            let mut story = Story { hour: 2, ..default() };
            story.flags.insert("along".into());
            for keys in [false, true] {
                let buttons = hud_buttons(&story, &view, keys);
                assert_eq!(buttons.len(), 3);
                assert!(buttons.iter().all(|(h, _, _)| h.at.x >= view.left() + 4.0), "{view:?}");
            }
        }
    }
}
