//! The notebook: everything found out so far, a page for each section, and a last page to think over the question you are at,
//! with hints for whoever asks. It is also where something is picked to use on somebody (`Picking`).

use crate::Mode;
use crate::font::{self, Font};
use crate::keys::{self, Keys, Using};
use crate::player::PointerInput;
use crate::save::SaveNow;
use crate::screen::GameCamera;
use crate::story::{Fact, SECTIONS, Story, fact};
use crate::talk::StartTalk;
use crate::ui::{self, Hit, UiRoot, View};
use bevy::{prelude::*, sprite::Anchor};

/// Whom something is being picked for ("wren", or "door" and "choice" at the end), if anybody.
#[derive(Resource, Default)]
pub struct Picking(pub Option<&'static str>);

const ROW: f32 = 18.0;
const TAB: f32 = 22.0;
/// The box at the bottom that shows the entry picked.
const DETAIL: f32 = 78.0;
const THINK: usize = SECTIONS.len();

/// What a tap or the action key is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Press {
    Tab(usize),
    Entry(usize),
    /// Use the entry on whoever it is being picked for.
    Use,
    Hint,
    More,
    Close,
}

#[derive(Resource, Default)]
pub struct Notebook {
    tab: usize,
    /// The first entry shown, where they don't all fit.
    from: usize,
    chosen: Option<&'static str>,
    hits: Vec<(Hit, Press)>,
    /// The entry the arrow keys are on.
    cursor: usize,
    up: f32,
    dirty: bool,
}

#[cfg(test)]
impl Notebook {
    pub fn at(&self, press: Press) -> Option<Vec2> {
        self.hits.iter().find(|(_, p)| *p == press).map(|(h, _)| h.at + Vec2::new(h.size.x, -h.size.y) / 2.0)
    }

    /// The entries of the page that is open.
    pub fn entries(&self, story: &Story) -> Vec<&'static str> {
        entries(story, self.tab).iter().map(|f| f.id).collect()
    }

    pub fn chosen(&self) -> Option<&'static str> {
        self.chosen
    }
}

#[derive(Component)]
struct Page;

pub struct NotebookPlugin;

impl Plugin for NotebookPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Picking>()
            .init_resource::<Notebook>()
            .add_systems(OnEnter(Mode::Notebook), open)
            .add_systems(Update, (input, draw).chain().run_if(in_state(Mode::Notebook)))
            .add_systems(OnExit(Mode::Notebook), close);
    }
}

/// The entries of a section, in the order they were found out, the latest first.
fn entries(story: &Story, tab: usize) -> Vec<&'static Fact> {
    let Some(section) = SECTIONS.get(tab) else {
        return vec![];
    };
    story.facts.iter().rev().filter_map(|id| fact(id)).filter(|f| f.section == *section).collect()
}

/// Open at the page with something new on it, else where it was left.
fn open(mut book: ResMut<Notebook>, story: Res<Story>, picking: Res<Picking>) {
    let new = (0..SECTIONS.len()).find(|t| entries(&story, *t).iter().any(|f| story.fresh.contains(f.id)));
    let tab = new.unwrap_or(book.tab);
    let tab = if tab == THINK && picking.0.is_some() { 0 } else { tab };
    *book = Notebook { tab, dirty: true, ..default() };
}

fn close(mut commands: Commands, pages: Query<Entity, With<Page>>) {
    for e in &pages {
        commands.entity(e).despawn();
    }
}

/// How the page is laid out on a screen: how many columns of entries, and how many rows.
fn grid(view: &View) -> (usize, usize) {
    let columns = if view.w >= 400.0 { 2 } else { 1 };
    // on a narrow screen Close has a row of its own, as tall as the page's full-screen button beside it
    let above = if columns == 1 { ui::FULLSCREEN_BUTTON } else { 0.0 };
    let room = view.h - 8.0 - above - (TAB + 4.0) - DETAIL - 10.0;
    (columns, (room / ROW) as usize)
}

/// The tabs' labels: the sections, and thinking it over (not while something is being picked).
fn tabs(picking: bool) -> Vec<&'static str> {
    let mut out = SECTIONS.to_vec();
    if !picking {
        out.push("Think");
    }
    out
}

/// Who something is being picked for, as the button says it.
fn to_whom(who: &str) -> String {
    match who {
        "door" => "Say it through the door".into(),
        "choice" => "Say it to Dr Hale".into(),
        _ => format!("Use it on {}", crate::story::name(who)),
    }
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    mut book: ResMut<Notebook>,
    story: Res<Story>,
    picking: Res<Picking>,
    font: Res<Font>,
    view: Res<View>,
    using: Res<Using>,
    root: Single<Entity, With<UiRoot>>,
    old: Query<Entity, With<Page>>,
    mut last: Local<Option<(View, bool)>>,
) {
    let now = Some((*view, using.keys()));
    if !book.dirty && *last == now {
        return;
    }
    *last = now;
    book.dirty = false;
    for e in &old {
        commands.entity(e).despawn();
    }
    let v = *view;
    let c = &mut commands;
    let page = c.spawn((Page, Transform::from_xyz(0.0, 0.0, 20.0), Visibility::default(), ChildOf(*root))).id();
    c.spawn((Sprite::from_color(ui::INK, Vec2::new(v.w + 2.0, v.h + 2.0)), Transform::from_xyz(0.0, 0.0, -1.0), ChildOf(page)));
    let mut hits = vec![];
    let left = v.left() + 5.0;
    let wide = v.w - 10.0;
    let mut y = v.top() - 5.0;

    // the tabs, clear of the page's full-screen button; on a narrow screen Close goes on a row of its own
    let (columns, rows) = grid(&v);
    let one_row = columns == 2;
    let close_w = font::width("Close") + 14.0;
    let labels = tabs(picking.0.is_some());
    let mut x = left;
    if !one_row {
        let hit = Hit { at: Vec2::new(left, y), size: Vec2::new(close_w, TAB) };
        ui::button(c, &font, page, hit, "Close", ui::BONE);
        hits.push((hit, Press::Close));
        font.spawn(c, page, &format!("{}  Notebook", story.time()), Vec2::new(left + close_w + 10.0, y - 7.0), ui::GOLD, None);
        y -= ui::FULLSCREEN_BUTTON;
    }
    let spare = wide - labels.iter().map(|l| font::width(l)).sum::<f32>() - if one_row { close_w + 4.0 + ui::FULLSCREEN_BUTTON } else { 0.0 };
    let pad = (spare / labels.len() as f32 - 3.0).floor().min(24.0);
    for (i, label) in labels.iter().enumerate() {
        let hit = Hit { at: Vec2::new(x, y), size: Vec2::new(font::width(label) + pad, TAB) };
        let new = entries(&story, i).iter().any(|f| story.fresh.contains(f.id));
        let b = ui::button(c, &font, page, hit, label, if i == book.tab { ui::GOLD } else { ui::ASH });
        if new {
            c.spawn((Sprite::from_color(ui::GOLD, Vec2::splat(4.0)), Transform::from_xyz(hit.size.x - 5.0, -5.0, 0.5), ChildOf(b)));
        }
        hits.push((hit, Press::Tab(i)));
        x += hit.size.x + 3.0;
    }
    if one_row {
        let hit = Hit { at: Vec2::new(v.right() - ui::FULLSCREEN_BUTTON - close_w - 2.0, y), size: Vec2::new(close_w, TAB) };
        ui::button(c, &font, page, hit, "Close", ui::BONE);
        hits.push((hit, Press::Close));
    }
    y -= TAB + 6.0;

    if book.tab == THINK {
        think(c, &font, page, &story, &mut hits, Vec2::new(left, y), wide, &v);
        book.hits = hits;
        return;
    }

    let list = entries(&story, book.tab);
    let fits = columns * rows;
    let shown = if list.len() > fits { fits - 1 } else { fits };
    let column = (wide / columns as f32).floor();
    let place = |k: usize| Vec2::new(left + (k / rows) as f32 * column, y - (k % rows) as f32 * ROW);
    if list.is_empty() {
        font.spawn(c, page, "Nothing yet.", Vec2::new(left + 4.0, y - 5.0), ui::STONE, None);
    }
    for (k, f) in list.iter().skip(book.from).take(shown).enumerate() {
        let at = place(k);
        let hit = Hit { at, size: Vec2::new(column - 4.0, ROW - 1.0) };
        let chosen = book.chosen == Some(f.id);
        if chosen {
            c.spawn((Sprite::from_color(ui::SLATE, hit.size), Anchor::TOP_LEFT, Transform::from_translation(at.extend(0.0)), ChildOf(page)));
        }
        let new = story.fresh.contains(f.id);
        font.spawn(c, page, f.title, at + Vec2::new(10.0, -5.0), if chosen || new { ui::GOLD } else { ui::BONE }, None);
        c.spawn((
            Sprite::from_color(if new { ui::GOLD } else { ui::STONE }, Vec2::splat(3.0)),
            Transform::from_translation((at + Vec2::new(4.0, -8.0)).extend(0.2)),
            ChildOf(page),
        ));
        if using.keys() && k + book.from == book.cursor {
            ui::cursor(c, page, hit, 3.0);
        }
        hits.push((hit, Press::Entry(k + book.from)));
    }
    if list.len() > fits {
        let hit = Hit { at: place(shown), size: Vec2::new(column - 4.0, ROW - 1.0) };
        font.spawn(c, page, "More...", hit.at + Vec2::new(10.0, -5.0), ui::ICE, None);
        hits.push((hit, Press::More));
    }

    // the entry picked, along the bottom
    let top = v.bottom() + 5.0 + DETAIL;
    let panel = ui::panel(c, page, Vec2::new(left, top), Vec2::new(wide, DETAIL), 0.5);
    let Some(f) = book.chosen.and_then(fact) else {
        let ask = if picking.0.is_some() { "Pick something to use." } else { "Pick something to read it again." };
        font.spawn(c, panel, ask, Vec2::new(8.0, -8.0), ui::ASH, Some(wide - 16.0));
        book.hits = hits;
        return;
    };
    font.spawn(c, panel, f.text, Vec2::new(8.0, -8.0), ui::BONE, Some(wide - 16.0));
    if let Some(who) = picking.0 {
        let label = to_whom(who);
        let w = font::width(&label) + 18.0;
        let hit = Hit { at: Vec2::new(left + wide - w - 4.0, top - DETAIL + 25.0), size: Vec2::new(w, 21.0) };
        ui::button(c, &font, page, hit, &label, ui::GOLD);
        hits.push((hit, Press::Use));
    }
    book.hits = hits;
}

/// The last page: the question you are at, and the hints read so far.
#[allow(clippy::too_many_arguments)]
fn think(c: &mut Commands, font: &Font, page: Entity, story: &Story, hits: &mut Vec<(Hit, Press)>, at: Vec2, wide: f32, v: &View) {
    let q = story.question();
    let mut y = at.y - 6.0;
    let mut write = |c: &mut Commands, text: &str, color| {
        font.spawn(c, page, text, Vec2::new(at.x + 6.0, y), color, Some(wide - 12.0));
        y -= font::wrap(text, wide - 12.0).len() as f32 * font::line() + 8.0;
    };
    write(c, q.text, ui::GOLD);
    for hint in q.hints.iter().take(story.hinted()) {
        write(c, hint, ui::BONE);
    }
    if story.hinted() < q.hints.len() {
        let label = if story.hinted() == 0 { "Give me a hint" } else { "Another hint, plainer" };
        let hit = Hit { at: Vec2::new(at.x + 6.0, (y - 4.0).max(v.bottom() + 30.0)), size: Vec2::new(150.0, 22.0) };
        ui::button(c, font, page, hit, label, ui::BONE);
        hits.push((hit, Press::Hint));
    }
}

#[allow(clippy::too_many_arguments)]
fn input(
    time: Res<Time>,
    pointer: PointerInput,
    camera: Single<&Camera, With<GameCamera>>,
    keys: Keys,
    view: Res<View>,
    mut book: ResMut<Notebook>,
    mut story: ResMut<Story>,
    mut picking: ResMut<Picking>,
    mut talk: ResMut<StartTalk>,
    mut mode: ResMut<NextState<Mode>>,
    mut save: MessageWriter<SaveNow>,
) {
    book.up += time.delta_secs();
    let tap = ui::tapped(&pointer, &camera, &view).and_then(|p| book.hits.iter().find(|(h, _)| h.contains(p)).map(|(_, a)| *a));
    let count = entries(&story, book.tab).len();
    let tabs = tabs(picking.0.is_some()).len();
    let step = keys.step();
    if step.x != 0 || keys.just(KeyCode::Tab) {
        let by = if step.x != 0 { step.x } else { 1 };
        let tab = (book.tab as i32 + by).rem_euclid(tabs as i32) as usize;
        turn_to(&mut book, tab);
    }
    if step.y != 0 && count > 0 {
        book.cursor = (book.cursor as i32 - step.y).rem_euclid(count as i32) as usize;
        let (columns, rows) = grid(&view);
        let page = if count > columns * rows { columns * rows - 1 } else { columns * rows };
        book.from = book.cursor / page * page;
        book.dirty = true;
    }
    let key = if keys.just(KeyCode::Escape) || keys.just(KeyCode::KeyN) || keys.just(KeyCode::KeyX) {
        Some(Press::Close)
    } else if keys.act() && book.up > keys::DEAF {
        let on = entries(&story, book.tab).get(book.cursor).map(|f| f.id);
        if book.tab == THINK {
            Some(Press::Hint)
        } else if picking.0.is_some() && on.is_some() && on == book.chosen {
            Some(Press::Use)
        } else {
            on.map(|_| Press::Entry(book.cursor))
        }
    } else {
        None
    };
    match tap.or(key) {
        Some(Press::Tab(i)) => turn_to(&mut book, i),
        Some(Press::Entry(i)) => {
            if let Some(f) = entries(&story, book.tab).get(i) {
                story.fresh.remove(f.id);
                book.chosen = Some(f.id);
                book.cursor = i;
                book.dirty = true;
            }
        }
        Some(Press::More) => {
            let (columns, rows) = grid(&view);
            let next = book.from + columns * rows - 1;
            book.from = if next >= count { 0 } else { next };
            book.cursor = book.from;
            book.dirty = true;
        }
        Some(Press::Hint) => {
            story.think();
            book.dirty = true;
        }
        Some(Press::Use) => {
            if let (Some(who), Some(id)) = (picking.0.take(), book.chosen) {
                talk.0 = story.show(who, id);
                mode.set(Mode::Explore);
            }
        }
        Some(Press::Close) => {
            save.write(SaveNow);
            if let Some(who) = picking.0.take() {
                talk.0 = story.unpick(who);
            }
            mode.set(Mode::Explore);
        }
        None => {}
    }
}

fn turn_to(book: &mut Notebook, tab: usize) {
    let hits = std::mem::take(&mut book.hits);
    *book = Notebook { tab, dirty: true, up: book.up, hits, ..default() };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::story::FACTS;

    const VIEWS: [View; 3] = [View { w: 236.0, h: 566.0 }, View { w: 566.0, h: 236.0 }, View { w: 480.0, h: 270.0 }];

    /// Every entry's title fits its row and its text fits the box, with room left for the button, held either way up.
    #[test]
    fn every_entry_fits() {
        for v in VIEWS {
            let (columns, rows) = grid(&v);
            assert!(rows >= 6, "{v:?}: {rows} rows");
            for f in FACTS {
                assert!(font::width(f.title) + 16.0 < (v.w - 10.0) / columns as f32, "{}: title too wide on {v:?}", f.id);
                let lines = font::wrap(f.text, v.w - 26.0).len() as f32;
                let button = if columns == 2 { 23.0 } else { 0.0 };
                assert!(8.0 + lines * font::line() + button <= DETAIL + 2.0, "{}: {lines} lines on {v:?}", f.id);
            }
        }
    }

    /// The tabs fit on one row, picking or not.
    #[test]
    fn the_tabs_fit() {
        for v in VIEWS {
            for picking in [false, true] {
                let labels = tabs(picking);
                let more = if grid(&v).0 == 2 { font::width("Close") + 18.0 + ui::FULLSCREEN_BUTTON } else { 0.0 };
                let w: f32 = labels.iter().map(|l| font::width(l) + 9.0).sum();
                assert!(w + more <= v.w - 10.0, "{v:?}: {w} + {more}");
            }
        }
    }

    /// The question you are at fits the last page with all its hints.
    #[test]
    fn the_hints_fit() {
        for q in crate::story::questions() {
            for v in VIEWS {
                let lines: usize = q.hints.iter().chain([&q.text]).map(|t| font::wrap(t, v.w - 22.0).len()).sum();
                assert!(lines as f32 * font::line() + 32.0 < v.h - 70.0, "{}", q.id);
            }
        }
    }
}
