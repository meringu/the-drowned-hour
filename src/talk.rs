//! Conversations: a box at the bottom of the screen that types out each line, a name tab for who's speaking,
//! and buttons for choices. A tap or the action key finishes the line being typed, then moves on. Lines heard before
//! can be skipped.

use crate::Mode;
use crate::font::{self, Font, Glyph};
use crate::keys::{self, Keys, Using};
use crate::map::{GoTo, Recast};
use crate::notebook::Picking;
use crate::player::PointerInput;
use crate::save::SaveNow;
use crate::screen::GameCamera;
use crate::story::{Answer, Step, Story};
use crate::ui::{self, Hit, ShowNote, UiRoot, View};
use bevy::prelude::*;
use std::collections::VecDeque;

pub const BOX_WIDTH: f32 = 464.0;
/// The text's width in the full-size box (story lines are checked to fit it in three lines).
pub const TEXT_WIDTH: f32 = BOX_WIDTH - 16.0;
pub const CHOICE_WIDTH: f32 = 220.0;
const BOX_HEIGHT: f32 = 44.0;
const SKIP: Vec2 = Vec2::new(56.0, 20.0);
/// An answer's button, and the room to the next.
const CHOICE_HEIGHT: f32 = 22.0;
const CHOICE_STEP: f32 = CHOICE_HEIGHT + 4.0;
const CHARS_PER_SECOND: f32 = 70.0;

/// Steps waiting to be said: push some to start a conversation.
#[derive(Resource, Default)]
pub struct StartTalk(pub Vec<Step>);

#[derive(Resource, Default)]
pub struct Talk {
    queue: VecDeque<Step>,
    shown: Option<Shown>,
    /// The notebook opens when the talk is over, to pick something for this.
    pick: Option<&'static str>,
    /// The ending the talk leads to, once it is over.
    ending: Option<&'static str>,
    /// The cut-in behind the box now ("" for none).
    flash: &'static str,
    /// The answer the action key picks.
    cursor: usize,
    /// The answer the mouse is over.
    hover: Option<usize>,
}

enum Shown {
    /// `old`: heard before, so it can be skipped.
    Line { who: &'static str, text: String, glyphs: usize, typed: f32, old: bool },
    /// `up`: seconds it has been on screen.
    Choice { options: Vec<Answer>, hits: Vec<Hit>, up: f32 },
}

/// The box and everything in it.
#[derive(Component)]
struct TalkBox;

/// A full-screen picture behind the box (the flood).
#[derive(Component)]
struct TalkFlash;

/// The size cut-ins are drawn at (tools/art/scenes.py).
const FLASH_SIZE: Vec2 = Vec2::new(480.0, 270.0);

/// The glyphs being typed out.
#[derive(Component)]
struct Typing;

/// The "more" marker, blinking once a line is out.
#[derive(Component)]
struct More;

/// What the talk shows now, for the playthrough test.
#[cfg(test)]
pub enum Showing {
    Line { who: &'static str, text: String, typed: bool },
    Choice(Vec<String>),
}

#[cfg(test)]
impl Talk {
    pub fn showing(&self) -> Option<Showing> {
        Some(match self.shown.as_ref()? {
            Shown::Line { who, text, glyphs, typed, .. } => Showing::Line { who, text: text.clone(), typed: *typed as usize >= *glyphs },
            Shown::Choice { options, .. } => Showing::Choice(options.iter().map(|a| a.label.clone()).collect()),
        })
    }

    /// Whatever is being said is over.
    pub fn shut(&mut self) {
        *self = Talk::default();
    }

    /// The middle of the nth answer's button.
    pub fn choice_at(&self, i: usize) -> Vec2 {
        match &self.shown {
            Some(Shown::Choice { hits, .. }) => hits[i].at + Vec2::new(hits[i].size.x, -hits[i].size.y) / 2.0,
            _ => Vec2::ZERO,
        }
    }
}

impl Talk {
    /// Whether choices are on screen.
    pub fn choosing(&self) -> bool {
        matches!(self.shown, Some(Shown::Choice { .. }))
    }
}

pub struct TalkPlugin;

impl Plugin for TalkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Talk>()
            .init_resource::<StartTalk>()
            .add_systems(Update, start)
            .add_systems(Update, relayout.before(input))
            .add_systems(Update, (input, typing).chain().run_if(in_state(Mode::Talk)));
    }
}

fn start(
    mut pending: ResMut<StartTalk>,
    mut talk: ResMut<Talk>,
    mut story: ResMut<Story>,
    state: Res<State<Mode>>,
    mut mode: ResMut<NextState<Mode>>,
    mut ctx: Ctx,
) {
    if pending.0.is_empty() || *state.get() == Mode::Talk {
        return;
    }
    talk.queue = std::mem::take(&mut pending.0).into();
    mode.set(Mode::Talk);
    advance(&mut talk, &mut story, &mut mode, &mut ctx, false);
}

/// What applying a step may touch.
#[derive(bevy::ecs::system::SystemParam)]
struct Ctx<'w, 's> {
    commands: Commands<'w, 's>,
    font: Res<'w, Font>,
    view: Res<'w, View>,
    using: Res<'w, Using>,
    root: Single<'w, 's, Entity, With<UiRoot>>,
    old: Query<'w, 's, Entity, With<TalkBox>>,
    flashes: Query<'w, 's, Entity, With<TalkFlash>>,
    assets: Res<'w, AssetServer>,
    notes: MessageWriter<'w, ShowNote>,
    recast: MessageWriter<'w, Recast>,
    goto: MessageWriter<'w, GoTo>,
    picking: ResMut<'w, Picking>,
    save: MessageWriter<'w, SaveNow>,
    ending: ResMut<'w, crate::credits::Ending>,
}

/// Apply steps until one needs the player (a line or a choice), then show it. With nothing left, the talk ends. `skip`: past
/// every line heard before, to the first new one or the next choice.
fn advance(talk: &mut Talk, story: &mut Story, mode: &mut NextState<Mode>, ctx: &mut Ctx, skip: bool) {
    for e in &ctx.old {
        ctx.commands.entity(e).despawn();
    }
    talk.shown = None;
    while let Some(step) = talk.queue.pop_front() {
        match step {
            Step::Say(who, text) => {
                let old = !story.heard.insert(crate::story::mark(who, &text));
                if skip && old {
                    continue;
                }
                let glyphs = show_line(ctx, who, &text, old);
                talk.shown = Some(Shown::Line { who, text, glyphs, typed: 0.0, old });
                return;
            }
            Step::Choose(options) => {
                talk.cursor = 0;
                talk.hover = None;
                let hits = show_choice(ctx, &options, 0, None);
                talk.shown = Some(Shown::Choice { options, hits, up: 0.0 });
                return;
            }
            step => {
                let done = story.apply(step);
                if let Some(note) = done.note {
                    ctx.notes.write(ShowNote(note));
                }
                if done.cut {
                    talk.queue.clear();
                }
                if let Some(who) = done.pick {
                    talk.queue.clear();
                    talk.pick = Some(who);
                }
                if let Some(id) = done.ending {
                    talk.queue.clear();
                    talk.ending = Some(id);
                }
                if done.recast {
                    ctx.recast.write(Recast);
                }
                if let Some((map, feet)) = done.goto {
                    ctx.goto.write(GoTo { map, feet });
                }
                if let Some(picture) = done.flash {
                    talk.flash = picture;
                    show_flash(ctx, picture);
                }
                for s in done.then.into_iter().rev() {
                    talk.queue.push_front(s);
                }
            }
        }
    }
    // the talk is over
    if !talk.flash.is_empty() {
        talk.flash = "";
        show_flash(ctx, "");
    }
    ctx.save.write(SaveNow);
    if let Some(who) = talk.pick.take() {
        ctx.picking.0 = Some(who);
        mode.set(Mode::Notebook);
    } else if let Some(id) = talk.ending.take() {
        ctx.ending.0 = id;
        mode.set(Mode::Credits);
    } else {
        mode.set(Mode::Explore);
    }
}

/// Put a cut-in behind the box, covering the whole screen however the phone is held, or take it away ("").
fn show_flash(ctx: &mut Ctx, picture: &str) {
    for e in &ctx.flashes {
        ctx.commands.entity(e).despawn();
    }
    if picture.is_empty() {
        return;
    }
    let view = *ctx.view;
    let size = FLASH_SIZE * (view.w / FLASH_SIZE.x).max(view.h / FLASH_SIZE.y);
    ctx.commands.spawn((
        TalkFlash,
        Sprite { image: ctx.assets.load(picture.to_string()), custom_size: Some(size), ..default() },
        Transform::from_xyz(0.0, 0.0, -1.0),
        ChildOf(*ctx.root),
    ));
}

/// The box's width on this screen: full size, or the screen's width less a margin when held upright.
fn box_width(view: &View) -> f32 {
    BOX_WIDTH.min((view.w - 12.0).floor())
}

/// Three lines fit the usual box; a narrow screen wraps to more, and the box grows to hold them.
fn box_height(text: &str, view: &View) -> f32 {
    let lines = font::wrap(text, box_width(view) - 16.0).len().max(3) as f32;
    BOX_HEIGHT + (lines - 3.0) * font::line()
}

/// Where the button that skips what was heard before goes: on the box's top edge, at its right.
fn skip_button(view: &View, top: f32) -> Hit {
    let right = (box_width(view) / 2.0).floor();
    Hit { at: Vec2::new(right - 6.0 - SKIP.x, top + SKIP.y - 1.0), size: SKIP }
}

fn show_line(ctx: &mut Ctx, who: &str, text: &str, old: bool) -> usize {
    let view = *ctx.view;
    let width = box_width(&view);
    let height = box_height(text, &view);
    let left = -(width / 2.0).floor();
    let top = view.bottom() + 6.0 + height;
    let holder = ctx
        .commands
        .spawn((TalkBox, Transform::default(), Visibility::default(), ChildOf(*ctx.root)))
        .id();
    let p = ui::panel(&mut ctx.commands, holder, Vec2::new(left, top), Vec2::new(width, height), 0.0);
    if !who.is_empty() {
        let w = font::width(who) + 12.0;
        let tab = ui::panel(&mut ctx.commands, holder, Vec2::new(left + 6.0, top + 14.0), Vec2::new(w, 15.0), 0.5);
        ctx.font.spawn(&mut ctx.commands, tab, who, Vec2::new(6.0, -4.0), ui::GOLD, None);
    }
    if old {
        let label = if ctx.using.keys() { "Skip: X" } else { "Skip" };
        ui::button(&mut ctx.commands, &ctx.font, holder, skip_button(&view, top), label, ui::BONE);
    } else if ctx.using.keys() {
        let w = font::width("Space") + 12.0;
        let tab = ui::panel(&mut ctx.commands, holder, Vec2::new(left + width - 6.0 - w, top + 14.0), Vec2::new(w, 15.0), 0.5);
        ctx.font.spawn(&mut ctx.commands, tab, "Space", Vec2::new(6.0, -4.0), ui::ASH, None);
    }
    let text_holder = ctx
        .commands
        .spawn((Typing, Transform::from_xyz(0.0, 0.0, 0.5), Visibility::default(), ChildOf(p)))
        .id();
    let n = ctx
        .font
        .spawn(&mut ctx.commands, text_holder, text, Vec2::new(8.0, -6.0), ui::BONE, Some(width - 16.0));
    ctx.commands.spawn((
        More,
        Sprite::from_color(ui::GOLD, Vec2::new(5.0, 3.0)),
        bevy::sprite::Anchor::TOP_LEFT,
        Transform::from_xyz(width - 12.0, -height + 7.0, 0.6),
        Visibility::Hidden,
        ChildOf(p),
    ));
    n
}

/// Where the answers go: stacked from the bottom of the screen at its right, in two columns when one is too tall.
pub fn choice_hits(n: usize, view: &View) -> Vec<Hit> {
    let rows = (((view.h - 12.0) / CHOICE_STEP) as usize).max(1);
    let columns = n.div_ceil(rows);
    let rows = n.div_ceil(columns);
    let width = CHOICE_WIDTH.min(((view.w - 8.0) / columns as f32 - 4.0).floor());
    let right = ((box_width(view) / 2.0).floor()).max((columns as f32 * (width + 4.0) / 2.0).floor());
    (0..n)
        .map(|i| {
            let (column, row) = (i / rows, i % rows);
            let top = view.bottom() + 6.0 + (rows - row) as f32 * CHOICE_STEP - 4.0;
            Hit { at: Vec2::new(right - (columns - column) as f32 * (width + 4.0) + 4.0, top), size: Vec2::new(width, CHOICE_HEIGHT) }
        })
        .collect()
}

fn show_choice(ctx: &mut Ctx, options: &[Answer], cursor: usize, hover: Option<usize>) -> Vec<Hit> {
    let holder = ctx
        .commands
        .spawn((TalkBox, Transform::default(), Visibility::default(), ChildOf(*ctx.root)))
        .id();
    let hits = choice_hits(options.len(), &ctx.view);
    for (i, (a, hit)) in options.iter().zip(&hits).enumerate() {
        // what was picked before is dimmer
        ui::button(&mut ctx.commands, &ctx.font, holder, *hit, &a.label, if a.old { ui::ASH } else { ui::BONE });
        if ctx.using.keys() && i == cursor || hover == Some(i) {
            ui::cursor(&mut ctx.commands, holder, *hit, 3.0);
        }
    }
    hits
}

fn input(
    pointer: PointerInput,
    camera: Single<&Camera, With<GameCamera>>,
    keys: Keys,
    mut talk: ResMut<Talk>,
    mut story: ResMut<Story>,
    mut mode: ResMut<NextState<Mode>>,
    mut ctx: Ctx,
) {
    let tap = ui::tapped(&pointer, &camera, &ctx.view);
    let over = ui::hovered(&pointer, *ctx.using, &camera, &ctx.view);
    talk.hover = match (&talk.shown, over) {
        (Some(Shown::Choice { hits, .. }), Some(p)) => hits.iter().position(|h| h.contains(p)),
        _ => None,
    };
    let (key, digit, step) = (keys.act(), keys.digit(), keys.step());
    let mut skip = keys.just(KeyCode::KeyX);
    if tap.is_none() && !key && !skip && digit.is_none() && step == IVec2::ZERO {
        return;
    }
    let talk = &mut *talk;
    match &mut talk.shown {
        Some(Shown::Line { glyphs, typed, old, text, .. }) => {
            let view = *ctx.view;
            let top = view.bottom() + 6.0 + box_height(text, &view);
            skip = *old && (skip || tap.is_some_and(|p| skip_button(&view, top).contains(p)));
            if !key && tap.is_none() && !skip {
                return;
            }
            if (*typed as usize) < *glyphs && !skip {
                *typed = *glyphs as f32;
                return;
            }
        }
        Some(Shown::Choice { options, hits, up }) => {
            talk.cursor = (talk.cursor as i32 + step.x - step.y).rem_euclid(options.len() as i32) as usize;
            let Some(i) = tap.and_then(|p| hits.iter().position(|h| h.contains(p))).or_else(|| {
                digit.filter(|&i| i < options.len()).or((key && *up >= keys::DEAF).then_some(talk.cursor))
            }) else {
                return;
            };
            skip = false;
            for s in options.swap_remove(i).then.into_iter().rev() {
                talk.queue.push_front(s);
            }
        }
        None => return,
    }
    advance(talk, &mut story, &mut mode, &mut ctx, skip);
}

/// The phone turned (or the window changed size): lay the box out again for the new screen, keeping the line as far
/// as it has been typed. Also when the cursor moves, the mouse comes over another answer, or the keyboard is picked up or put down.
fn relayout(mut seen: Local<Option<View>>, mut marked: Local<(bool, usize, Option<usize>)>, mut talk: ResMut<Talk>, mut ctx: Ctx) {
    let view = *ctx.view;
    let turned = seen.is_some_and(|v| v != view);
    *seen = Some(view);
    if turned && !talk.flash.is_empty() {
        show_flash(&mut ctx, talk.flash);
    }
    let talk = &mut *talk;
    let cursor = if talk.choosing() { talk.cursor } else { 0 };
    let hover = talk.hover;
    let moved = *marked != (ctx.using.keys(), cursor, hover);
    *marked = (ctx.using.keys(), cursor, hover);
    if !(turned || moved) || talk.shown.is_none() {
        return;
    }
    for e in &ctx.old {
        ctx.commands.entity(e).despawn();
    }
    match &mut talk.shown {
        Some(Shown::Line { who, text, glyphs, old, .. }) => *glyphs = show_line(&mut ctx, who, text, *old),
        Some(Shown::Choice { options, hits, .. }) => *hits = show_choice(&mut ctx, options, cursor, hover),
        None => {}
    }
}

fn typing(
    time: Res<Time>,
    mut talk: ResMut<Talk>,
    holders: Query<&Children, With<Typing>>,
    mut glyphs: Query<(&Glyph, &mut Visibility), Without<More>>,
    mut more: Query<&mut Visibility, With<More>>,
) {
    if let Some(Shown::Choice { up, .. }) = &mut talk.shown {
        *up += time.delta_secs();
    }
    let Some(Shown::Line { glyphs: total, typed, .. }) = &mut talk.shown else {
        return;
    };
    *typed = (*typed + time.delta_secs() * CHARS_PER_SECOND).min(*total as f32);
    let shown = *typed as usize;
    for children in &holders {
        for &c in children {
            if let Ok((g, mut v)) = glyphs.get_mut(c) {
                let want = if g.0 < shown { Visibility::Inherited } else { Visibility::Hidden };
                if *v != want {
                    *v = want;
                }
            }
        }
    }
    let blink = shown >= *total && (time.elapsed_secs() * 2.0) as i32 % 2 == 0;
    for mut v in &mut more {
        let want = if blink { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
}
