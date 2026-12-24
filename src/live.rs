//! The game played through its own screen in `cargo test`: the real app (every plugin but the window, the graphics card and the
//! sound), with time stepped by hand. A play-through worked out in src/story/tests.rs is a list of `Act`s; this finds each
//! person, thing and door on the screen, taps it as a finger would, walks, reads, picks answers and uses the notebook. Or it
//! does all that with the keyboard alone. After every act the clock and the place have to be what the story said.

use crate::interact::{Aim, Goal, Nearby, REACH, Targets};
use crate::map::{CurrentMap, ExitSpot, Npc, ThingSpot};
use crate::nav::NavGrid;
use crate::notebook::{Notebook, Press};
use crate::player::{FEET, LastTap, Player};
use crate::screen::GameCamera;
use crate::story::{SECTIONS, Story, fact};
use crate::talk::{Showing, StartTalk, Talk};
use crate::title::Title;
use crate::ui::{Button, Hud, View};
use crate::{GamePlugins, Mode};
use bevy::{
    ecs::{schedule::SingleThreadedExecutor, system::RunSystemOnce},
    input::{
        ButtonState, InputPlugin,
        keyboard::{Key, KeyboardInput, NativeKey},
        touch::{TouchInput, TouchPhase},
    },
    prelude::*,
    state::app::StatesPlugin,
    time::TimeUpdateStrategy,
    window::PrimaryWindow,
};
use std::time::Duration;

/// Game seconds a frame: a slow phone's 20 a second.
const FRAME: f32 = 0.05;
/// How many taps at the same target may come to nothing.
const TRIES: u32 = 8;

/// The two ways a phone is held (logical pixels).
pub const SIDEWAYS: Vec2 = Vec2::new(844.0, 390.0);
pub const UPRIGHT: Vec2 = Vec2::new(390.0, 844.0);
/// A window on a desktop, played with the keyboard.
pub const DESKTOP: Vec2 = Vec2::new(1280.0, 720.0);

/// One thing a player does.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Go(String),
    Talk(String),
    Look(String),
    /// Pick the answer that says this.
    Choose(String),
    /// Use this from the notebook.
    Show(String),
    /// Wait until this minute.
    Until(i32),
    /// Ask to wait, and be given the choice how long.
    Wait,
}

/// An act, and the hour, the minute and the map it leaves you at.
pub type Acts = Vec<(Act, (u32, i32, String))>;

pub struct Live {
    app: App,
    /// Played with the keyboard, not by taps.
    keys: bool,
    /// The arrows held down.
    down: Vec<KeyCode>,
    pub frames: u64,
    tries: u32,
    pub taps: u64,
}

impl Live {
    /// Opens the game as the page does, with whatever is saved in this thread's slot, held `size`.
    pub fn open(size: Vec2, keys: bool) -> Self {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            StatesPlugin,
            InputPlugin,
            TransformPlugin,
            AssetPlugin::default(),
            WindowPlugin {
                primary_window: Some(Window { resolution: (size.x as u32, size.y as u32).into(), ..default() }),
                ..default()
            },
        ))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<TextureAtlasLayout>()
        .init_asset::<bevy_kira_audio::AudioSource>()
        .init_resource::<bevy::render::texture::ManualTextureViews>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(FRAME)))
        .add_systems(
            PostUpdate,
            bevy::render::camera::camera_system.after(crate::screen::FitCamera).before(TransformSystems::Propagate),
        )
        .add_plugins(GamePlugins);
        app.finish();
        app.cleanup();
        // one thread: the systems are tiny, handing them round costs more than running them
        for (_, s) in app.world_mut().resource_mut::<Schedules>().iter_mut() {
            s.set_executor(SingleThreadedExecutor::new());
        }
        let mut live = Live { app, keys, down: vec![], frames: 0, tries: 0, taps: 0 };
        live.step(2);
        live
    }

    /// The title: press New game or Continue (the first button that says so) once everything is in.
    pub fn start(&mut self, button: &str) -> Result<(), String> {
        for _ in 0..200 {
            self.step(1);
            if self.mode() != Mode::Title {
                return Ok(());
            }
            let title = self.app.world().resource::<Title>();
            match (title.button(button), title.steps_to(button)) {
                (Some(_), Some(steps)) if self.keys => {
                    for _ in 0..steps {
                        self.key(KeyCode::ArrowDown);
                    }
                    self.key(KeyCode::Space);
                }
                (Some(p), _) => self.tap_ui(p),
                _ => {}
            }
        }
        let camera = self.camera();
        let at = self.app.world().resource::<Title>().button(button);
        Err(format!("the title's {button:?} (at {at:?}) starts nothing: {:?}, camera {camera:?}, view {:?}", self.mode(), self.view()))
    }

    fn step(&mut self, n: u32) {
        for _ in 0..n {
            self.app.update();
            self.frames += 1;
        }
    }

    pub fn mode(&self) -> Mode {
        self.app.world().resource::<State<Mode>>().get().clone()
    }

    pub fn story(&self) -> &Story {
        self.app.world().resource::<Story>()
    }

    pub fn feet(&mut self) -> Vec2 {
        let w = self.app.world_mut();
        w.query_filtered::<&Transform, With<Player>>().single(w).map_or(Vec2::ZERO, |t| t.translation.truncate() + FEET)
    }

    // ---- fingers

    /// A finger down at a point of the window for two frames, then up.
    fn tap(&mut self, at: Vec2) {
        self.press(at, 2);
    }

    fn press(&mut self, at: Vec2, down: u32) {
        self.taps += 1;
        let w = self.app.world_mut();
        let window = w.query_filtered::<Entity, With<PrimaryWindow>>().single(w).unwrap();
        for (phase, frames) in [(TouchPhase::Started, down), (TouchPhase::Ended, 1)] {
            self.app.world_mut().write_message(TouchInput { phase, position: at, window, force: None, id: 1 });
            self.step(frames);
        }
    }

    // ---- keys

    fn send_key(&mut self, key_code: KeyCode, state: ButtonState) {
        let w = self.app.world_mut();
        let window = w.query_filtered::<Entity, With<PrimaryWindow>>().single(w).unwrap();
        let logical_key = Key::Unidentified(NativeKey::Unidentified);
        w.write_message(KeyboardInput { key_code, logical_key, state, text: None, repeat: false, window });
    }

    /// A key down for two frames, then up.
    fn key(&mut self, key: KeyCode) {
        self.taps += 1;
        self.send_key(key, ButtonState::Pressed);
        self.step(2);
        self.send_key(key, ButtonState::Released);
        self.step(1);
    }

    /// Hold the arrows for this way, and let go of the others.
    fn steer(&mut self, way: IVec2) {
        let want: Vec<KeyCode> = [
            (way.x < 0, KeyCode::ArrowLeft),
            (way.x > 0, KeyCode::ArrowRight),
            (way.y < 0, KeyCode::ArrowDown),
            (way.y > 0, KeyCode::ArrowUp),
        ]
        .into_iter()
        .filter_map(|(on, k)| on.then_some(k))
        .collect();
        for k in self.down.clone() {
            if !want.contains(&k) {
                self.send_key(k, ButtonState::Released);
            }
        }
        for &k in &want {
            if !self.down.contains(&k) {
                self.send_key(k, ButtonState::Pressed);
            }
        }
        self.down = want;
    }

    /// Go on from something to read: a tap there, or the action key.
    fn go_on(&mut self, at: Vec2) {
        if self.keys { self.key(KeyCode::Space) } else { self.tap_ui(at) }
    }

    fn view(&self) -> View {
        *self.app.world().resource::<View>()
    }

    /// The camera's part of the window, and where its middle is in the world.
    fn camera(&mut self) -> (Rect, Vec2) {
        let w = self.app.world_mut();
        let (c, t) = w.query_filtered::<(&Camera, &GlobalTransform), With<GameCamera>>().single(w).unwrap();
        (c.logical_viewport_rect().expect("the camera has a window"), t.translation().truncate())
    }

    /// Tap a point of the interface (its middle is 0, 0).
    fn tap_ui(&mut self, p: Vec2) {
        let at = self.window_point(p);
        self.tap(at);
    }

    /// A point of the interface (its middle is 0, 0) in the window.
    fn window_point(&mut self, p: Vec2) -> Vec2 {
        let (rect, v) = (self.camera().0, self.view());
        rect.min + Vec2::new((p.x - v.left()) / v.w, (v.top() - p.y) / v.h) * rect.size()
    }

    /// Move the mouse to a point of the interface, and a frame on.
    fn hover_ui(&mut self, p: Vec2) {
        let at = self.window_point(p);
        let w = self.app.world_mut();
        let (window, mut win) = w.query_filtered::<(Entity, &mut Window), With<PrimaryWindow>>().single_mut(w).unwrap();
        let from = win.cursor_position().unwrap_or(Vec2::ZERO);
        win.set_cursor_position(Some(at));
        w.write_message(bevy::window::CursorMoved { window, position: at, delta: Some(at - from) });
        self.step(2);
    }

    /// Whether a point of the world is on the screen, clear of its edges, the clock and the buttons.
    fn on_screen(&mut self, p: Vec2) -> bool {
        let (v, mid) = (self.view(), self.camera().1);
        let ui = p - mid;
        let button = crate::ui::FULLSCREEN_BUTTON;
        ui.x > v.left() + 6.0
            && ui.x < v.left() + v.w - 6.0
            && ui.y > v.bottom() + 6.0
            && ui.y < v.top() - 6.0
            && !(ui.y > v.top() - button && ui.x > v.left() + v.w - button)
            && self.app.world().resource::<Hud>().button_at(ui).is_none()
    }

    fn tap_world(&mut self, p: Vec2) {
        let mid = self.camera().1;
        self.tap_ui(p - mid);
    }

    /// What the game takes a tap at this point of the world for.
    fn taken_for(&mut self, p: Vec2) -> Option<Goal> {
        self.app.world_mut().run_system_once(move |t: Targets| t.pick(p)).unwrap()
    }

    // ---- acts

    /// Read on until there is something to do: an answer to pick, the notebook, the credits, or walking about.
    fn settle(&mut self) -> Result<(), String> {
        let mut quiet = 0;
        for _ in 0..4000 {
            match self.mode() {
                Mode::Talk => match self.app.world().resource::<Talk>().showing() {
                    None => self.step(1),
                    Some(Showing::Choice(_)) => return Ok(()),
                    Some(Showing::Line { .. }) => self.go_on(Vec2::ZERO),
                },
                // what ends a talk starts (another map, another talk) takes a few frames to show
                Mode::Explore if quiet < 4 || !self.app.world().resource::<StartTalk>().0.is_empty() => {
                    quiet += 1;
                    self.step(1);
                }
                _ => {
                    self.step(2);
                    return Ok(());
                }
            }
        }
        Err("the talk never ends".into())
    }

    /// Play the whole list, checking the clock and the place after every act.
    pub fn play(&mut self, acts: &Acts) {
        self.settle().unwrap();
        for (n, (act, after)) in acts.iter().enumerate() {
            let before = (self.story().hour, self.story().now, self.story().map.clone());
            let result = self.act(act).and_then(|()| self.settle());
            let now = (self.story().hour, self.story().now, self.story().map.clone());
            if result.is_err() || now != *after {
                let tap = self.app.world().resource::<LastTap>();
                let tap = format!("last tap at {:.0} taken for {:?}", tap.0, tap.1);
                panic!("act {n}, {act:?} from {before:?}: {result:?}, left at {now:?} not {after:?}; {:?}, feet {:.0}, {tap}", self.mode(), self.feet());
            }
        }
    }

    fn act(&mut self, act: &Act) -> Result<(), String> {
        self.tries = 0;
        match act {
            Act::Choose(label) => self.choose(label),
            Act::Show(id) => self.show(id),
            Act::Wait => self.press_hud(Button::Wait),
            Act::Until(minute) => {
                while self.mode() == Mode::Explore && self.story().now < *minute {
                    let left = *minute - self.story().now;
                    self.press_hud(Button::Wait)?;
                    self.settle()?;
                    self.choose(if left >= 5 { "Wait 5 minutes" } else { "Wait 1 minute" })?;
                    self.settle()?;
                }
                Ok(())
            }
            Act::Talk(who) if who == "wren" && self.story().is("along") => self.press_hud(Button::Wren),
            Act::Go(_) | Act::Talk(_) | Act::Look(_) => {
                if self.mode() != Mode::Explore {
                    return Err("not walking about".into());
                }
                let from = self.app.world().resource::<CurrentMap>().name.clone();
                while self.mode() == Mode::Explore && self.app.world().resource::<StartTalk>().0.is_empty() && !self.moved(&from) {
                    if self.keys { self.walk_up(act, &from)? } else { self.approach(act, &from)? }
                }
                Ok(())
            }
        }
    }

    fn moved(&self, from: &str) -> bool {
        self.app.world().resource::<CurrentMap>().name != from
    }

    fn press_hud(&mut self, button: Button) -> Result<(), String> {
        if self.keys {
            self.key(match button {
                Button::Notebook => KeyCode::KeyN,
                Button::Wait => KeyCode::KeyC,
                Button::Wren => KeyCode::KeyT,
            });
            return Ok(());
        }
        let hud = self.app.world().resource::<Hud>();
        let hit = hud.0.iter().find(|(_, b)| *b == button).map(|(h, _)| *h).ok_or_else(|| format!("no {button:?} button"))?;
        self.tap_ui(hit.at + Vec2::new(hit.size.x, -hit.size.y) / 2.0);
        Ok(())
    }

    /// Pick an answer.
    fn choose(&mut self, label: &str) -> Result<(), String> {
        let Some(Showing::Choice(all)) = self.app.world().resource::<Talk>().showing() else {
            return Err("nothing to choose from".into());
        };
        let i = all.iter().position(|l| l == label).ok_or_else(|| format!("not among {all:?}"))?;
        if self.keys {
            for _ in 0..i {
                self.key(KeyCode::ArrowDown);
            }
            // the action key is deaf for a moment, so that hurrying a line along picks nothing
            self.step((crate::keys::DEAF / FRAME) as u32 + 1);
            self.key(KeyCode::Space);
        } else {
            let p = self.app.world().resource::<Talk>().choice_at(i);
            self.tap_ui(p);
        }
        Ok(())
    }

    /// Find something in the notebook, which is open, and use it.
    fn show(&mut self, id: &str) -> Result<(), String> {
        if self.mode() != Mode::Notebook {
            return Err("the notebook isn't open".into());
        }
        let section = SECTIONS.iter().position(|s| *s == fact(id).unwrap().section).unwrap();
        self.step((crate::keys::DEAF / FRAME) as u32 + 1);
        for _ in 0..SECTIONS.len() {
            let page = self.app.world().resource::<Notebook>().entries(self.story());
            if page.contains(&id) {
                break;
            }
            if self.keys { self.key(KeyCode::ArrowRight) } else { self.press_book(Press::Tab(section))? }
        }
        let at = self.app.world().resource::<Notebook>().entries(self.story()).iter().position(|f| *f == id);
        let at = at.ok_or_else(|| format!("{id} is on no page"))?;
        if self.keys {
            for _ in 0..at {
                self.key(KeyCode::ArrowDown);
            }
            self.key(KeyCode::Space);
        } else {
            for _ in 0..8 {
                if self.app.world().resource::<Notebook>().at(Press::Entry(at)).is_some() {
                    break;
                }
                self.press_book(Press::More)?;
            }
            self.press_book(Press::Entry(at))?;
        }
        if self.app.world().resource::<Notebook>().chosen() != Some(id) {
            return Err(format!("{id} isn't picked"));
        }
        if self.keys { self.key(KeyCode::Space) } else { self.press_book(Press::Use)? }
        Ok(())
    }

    fn press_book(&mut self, press: Press) -> Result<(), String> {
        let at = self.app.world().resource::<Notebook>().at(press).ok_or_else(|| format!("no {press:?} in the notebook"))?;
        self.tap_ui(at);
        self.step(1);
        Ok(())
    }

    /// The target: who or what it is, where, and points of it to tap, best first.
    fn target(&mut self, act: &Act) -> Result<(Aim, Vec2, Vec<Vec2>), String> {
        let over = |r: Rect| -> Vec<Vec2> {
            let at = |x: f32, y: f32| r.min + r.size() * Vec2::new(x, y);
            [(0.5, 0.5), (0.5, 0.25), (0.5, 0.75), (0.25, 0.5), (0.75, 0.5), (0.25, 0.25), (0.75, 0.75), (0.1, 0.5), (0.9, 0.5), (0.5, 0.9)]
                .map(|(x, y)| at(x, y))
                .to_vec()
        };
        let body = |feet: Vec2| Rect::new(feet.x - 8.0, feet.y, feet.x + 8.0, feet.y + 26.0);
        let w = self.app.world_mut();
        let found = match act {
            Act::Talk(who) => w.query::<(Entity, &Npc)>().iter(w).find(|(_, n)| n.name == *who).map(|(e, n)| (Aim::Person(e), n.feet, over(body(n.feet + Vec2::Y * n.up)))),
            Act::Look(what) => w.query::<(Entity, &ThingSpot)>().iter(w).find(|(_, t)| t.name == *what).map(|(e, t)| {
                let mut points = t.picture.map(over).unwrap_or_default();
                points.push(t.at);
                (Aim::Thing(e), t.at, points)
            }),
            Act::Go(door) => w.query::<(Entity, &ExitSpot)>().iter(w).find(|(_, x)| x.exit.door == *door).map(|(e, x)| {
                let at = Vec2::new(x.exit.x, x.exit.y);
                let mut points = x.rect.map(over).unwrap_or_default();
                points.extend([at, at + Vec2::X * 12.0, at - Vec2::X * 12.0, at + Vec2::Y * 12.0, at - Vec2::Y * 12.0]);
                (Aim::Exit(e), at, points)
            }),
            _ => None,
        };
        found.ok_or_else(|| "it isn't on the map".into())
    }

    /// Stand at a spot of a map early in an ordinary hour, with every way open and nothing being said. False if it is blocked.
    fn put(&mut self, map: &str, feet: Vec2) -> bool {
        self.steer(IVec2::ZERO);
        self.app.world_mut().resource_mut::<Talk>().shut();
        self.app.world_mut().resource_mut::<StartTalk>().0.clear();
        self.app.world_mut().resource_mut::<NextState<Mode>>().set(Mode::Explore);
        self.step(2);
        {
            let mut story = self.app.world_mut().resource_mut::<Story>();
            (story.hour, story.now, story.map) = (3, 3, map.into());
            story.flags = ["up", "key"].map(String::from).into();
            story.ever.insert("allotments".into());
        }
        self.app.world_mut().write_message(crate::map::GoTo { map: map.into(), feet });
        self.step(3);
        self.app.world().resource::<CurrentMap>().name == map
    }

    /// Tap the target if it can be seen, else the ground towards it, and walk until something comes of it.
    fn approach(&mut self, act: &Act, from: &str) -> Result<(), String> {
        let (aim, at, points) = self.target(act)?;
        let hit = points.iter().copied().find(|&p| self.on_screen(p) && self.taken_for(p).is_some_and(|g| g.aim == aim));
        let feet = self.feet();
        let p = match hit.or_else(|| self.step_towards(feet, at)) {
            Some(p) => p,
            None => {
                let got: Vec<_> = points.iter().map(|&p| (p, self.on_screen(p), self.taken_for(p).map(|g| g.aim))).collect();
                return Err(format!("no way to {at:.0} that a tap can show; taps on it ({aim:?}) get {got:.0?}"));
            }
        };
        self.tries += 1;
        if self.tries > TRIES + if hit.is_some() { 0 } else { 12 } {
            return Err("tapped again and again, and nothing comes of it".into());
        }
        self.tap_world(p);
        // walking: until something happens or the walk is over
        let (mut still, mut last) = (0, feet);
        for _ in 0..1200 {
            if self.mode() != Mode::Explore || !self.app.world().resource::<StartTalk>().0.is_empty() || self.moved(from) || still > 12 {
                break;
            }
            self.step(1);
            let now = self.feet();
            still = if now.distance(last) < 0.2 { still + 1 } else { 0 };
            last = now;
        }
        Ok(())
    }

    /// A bare bit of ground on the way to `at`, as far along as the screen shows.
    fn step_towards(&mut self, feet: Vec2, at: Vec2) -> Option<Vec2> {
        let w = self.app.world_mut();
        let doors: Vec<Rect> = w.query::<&ExitSpot>().iter(w).map(|x| x.exit.zone()).filter(|z| !z.contains(at)).collect();
        let nav = w.resource::<NavGrid>().clone();
        let route = nav.avoiding(&doors, crate::interact::DOOR_KEEP, feet).route_near(feet, at, 24.0);
        let mut from = feet;
        let mut spots = vec![];
        for to in route {
            let n = (from.distance(to) / 8.0).ceil().max(1.0);
            spots.extend((1..=n as i32).map(|k| from.lerp(to, k as f32 / n)));
            from = to;
        }
        if let Some(p) = spots.into_iter().rev().find(|&p| p.distance(feet) > 10.0 && self.on_screen(p) && self.taken_for(p).is_none()) {
            return Some(p);
        }
        // a picture covers the way: any bare ground that gets nearer by walking
        let length = |from: Vec2, r: Vec<Vec2>| r.iter().fold((0.0, from), |(d, a), &b| (d + a.distance(b), b)).0;
        let (v, mid) = (self.view(), self.camera().1);
        let (w, h) = ((v.w / 48.0) as i32, (v.h / 48.0) as i32);
        (-w..=w)
            .flat_map(|x| (-h..=h).map(move |y| mid + Vec2::new(x as f32, y as f32) * 24.0))
            .filter(|&p| p.distance(feet) > 10.0 && nav.walkable(nav.cell_at(p)) && self.on_screen(p) && self.taken_for(p).is_none())
            .map(|p| (length(p, nav.route(p, at)), p))
            .filter(|(d, _)| *d > 0.0 && *d + 8.0 < length(feet, nav.route(feet, at)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, p)| p)
    }

    /// With the arrows: walk to where the action key is for the target and press it, or walk into a door.
    fn walk_up(&mut self, act: &Act, from: &str) -> Result<(), String> {
        let (aim, at, _) = self.target(act)?;
        let door = matches!(act, Act::Go(_));
        self.tries += 1;
        if self.tries > TRIES {
            return Err(format!("walked up to {at:.0} again and again, and nothing comes of it"));
        }
        // a door only opens on stepping onto it: off it first
        let feet = self.feet();
        let w = self.app.world_mut();
        if door && w.query::<&ExitSpot>().iter(w).any(|x| x.exit.zone().contains(at) && x.exit.zone().inflate(1.0).contains(feet)) {
            let off = self.cells_round(at, 28.0).into_iter().filter(|(_, p)| p.distance(at) > 16.0).map(|(c, _)| c).collect();
            self.walk_to(off, at, act, from)?;
        }
        let there: Vec<IVec2> = if door {
            // a door at the foot of a building is pressed up against: from the nearest open ground
            let round = (3..8).map(|k| self.cells_round(at, 4.0 * k as f32)).find(|c| !c.is_empty());
            round.unwrap_or_default().into_iter().map(|(c, _)| c).collect()
        } else {
            let cells = self.cells_round(at, REACH);
            let ways = move |p: Vec2| face(at - p).as_vec2().normalize_or_zero();
            let near = move |t: Targets| {
                let marked = |p: Vec2| t.near(p, ways(p)).is_some_and(|g| g.aim == aim && g.at.distance(p) <= REACH - 3.0);
                cells.iter().filter(|(_, p)| marked(*p)).map(|(c, _)| *c).collect::<Vec<_>>()
            };
            self.app.world_mut().run_system_once(near).unwrap()
        };
        if there.is_empty() {
            return Err(format!("nowhere to stand where the action key is for {at:.0} ({aim:?})"));
        }
        if self.walk_to(there, at, act, from)? {
            return Ok(());
        }
        if door {
            // the last step, onto the spot itself
            for _ in 0..8 {
                if self.mode() == Mode::Explore && self.app.world().resource::<StartTalk>().0.is_empty() && !self.moved(from) {
                    let feet = self.feet();
                    self.steer(face(at - feet));
                    self.step(1);
                }
            }
            self.steer(IVec2::ZERO);
            self.step(2);
            return Ok(());
        }
        // turn to it, and the key if it is what's marked
        let feet = self.feet();
        self.steer(face(at - feet));
        self.step(1);
        self.steer(IVec2::ZERO);
        self.step(2);
        if self.mode() == Mode::Explore && self.app.world().resource::<Nearby>().0.is_some_and(|g| g.aim == aim) {
            self.key(KeyCode::Space);
            self.step(2);
        }
        Ok(())
    }

    /// The walkable cells with their middles within `far` of a point.
    fn cells_round(&self, at: Vec2, far: f32) -> Vec<(IVec2, Vec2)> {
        let nav = self.app.world().resource::<NavGrid>();
        let (min, max) = (nav.cell_at(at - far), nav.cell_at(at + far));
        (min.y..=max.y)
            .flat_map(|y| (min.x..=max.x).map(move |x| IVec2::new(x, y)))
            .map(|c| (c, nav.centre(c)))
            .filter(|(c, p)| nav.walkable(*c) && p.distance(at) <= far)
            .collect()
    }

    /// Walk to the nearest of these cells, holding the arrows, round doors. True if something happened on the way.
    fn walk_to(&mut self, there: Vec<IVec2>, at: Vec2, act: &Act, from: &str) -> Result<bool, String> {
        let start = self.frames;
        let mut ways = vec![];
        let (mut last, mut still) = (self.feet(), 0);
        let result = loop {
            if self.mode() != Mode::Explore || !self.app.world().resource::<StartTalk>().0.is_empty() || matches!(act, Act::Go(_)) && self.moved(from) {
                break Ok(true);
            }
            let feet = self.feet();
            let cell = {
                let nav = self.app.world().resource::<NavGrid>();
                nav.nearest_walkable(nav.cell_at(feet)).unwrap_or_default()
            };
            if there.contains(&cell) {
                break Ok(false);
            }
            let width = self.app.world().resource::<NavGrid>().width;
            let cost = |ways: &[i32], c: IVec2| ways.get((c.y * width + c.x) as usize).copied().unwrap_or(i32::MAX);
            if cost(&ways, cell) == i32::MAX {
                ways = self.plan(&there, cell, at);
                if cost(&ways, cell) == i32::MAX {
                    break Err(format!("no way on foot to {at:.0}"));
                }
            }
            let nav = self.app.world().resource::<NavGrid>();
            let next = STEPS
                .into_iter()
                .filter(|&d| open(nav, cell, d))
                .min_by_key(|&d| cost(&ways, cell + d).saturating_add(if d.x != 0 && d.y != 0 { 14 } else { 10 }))
                .unwrap_or_default();
            // brushing something, the feet are just outside their cell: back into it first
            let way = if nav.cell_at(feet) == cell { next } else { face(nav.centre(cell) - feet) };
            self.steer(way);
            self.step(1);
            let now = self.feet();
            still = if now.distance(last) < 0.2 { still + 1 } else { 0 };
            last = now;
            if still > 20 {
                break Err(format!("the arrows {way} get nowhere, on the way to {at:.0}"));
            }
            if (self.frames - start) as f32 * FRAME > 90.0 {
                break Err(format!("walked and walked, and never got to {at:.0}"));
            }
        };
        self.steer(IVec2::ZERO);
        self.step(1);
        result
    }

    /// How far every cell is from the nearest of `there`, out to `from`: clear of doors if there is a way.
    fn plan(&mut self, there: &[IVec2], from: IVec2, at: Vec2) -> Vec<i32> {
        let w = self.app.world_mut();
        let doors: Vec<Rect> = w.query::<&ExitSpot>().iter(w).map(|x| x.exit.zone()).filter(|z| !z.contains(at)).collect();
        let nav = w.resource::<NavGrid>();
        let feet = nav.centre(from);
        let shy = nav.avoiding(&doors, crate::interact::DOOR_KEEP, feet);
        let mut cost = vec![];
        for grid in [shy, nav.clone()] {
            cost = vec![i32::MAX; (grid.width * grid.height) as usize];
            let index = |c: IVec2| (c.y * grid.width + c.x) as usize;
            let mut open_cells = std::collections::BinaryHeap::new();
            for &c in there.iter().filter(|c| grid.walkable(**c)) {
                cost[index(c)] = 0;
                open_cells.push((std::cmp::Reverse(0), c.x, c.y));
            }
            while let Some((std::cmp::Reverse(d), x, y)) = open_cells.pop() {
                let c = IVec2::new(x, y);
                if c == from {
                    return cost;
                }
                if d > cost[index(c)] {
                    continue;
                }
                for s in STEPS.into_iter().filter(|&s| open(&grid, c, s)) {
                    let (n, nd) = (c + s, d + if s.x != 0 && s.y != 0 { 14 } else { 10 });
                    if nd < cost[index(n)] {
                        cost[index(n)] = nd;
                        open_cells.push((std::cmp::Reverse(nd), n.x, n.y));
                    }
                }
            }
        }
        cost
    }

}

/// The eight ways the arrows walk.
const STEPS: [IVec2; 8] = [
    IVec2::new(1, 0), IVec2::new(-1, 0), IVec2::new(0, 1), IVec2::new(0, -1),
    IVec2::new(1, 1), IVec2::new(1, -1), IVec2::new(-1, 1), IVec2::new(-1, -1),
];

/// Whether the feet can step this way from a cell, without cutting a corner.
fn open(nav: &NavGrid, c: IVec2, d: IVec2) -> bool {
    nav.walkable(c + d) && nav.walkable(c + IVec2::new(d.x, 0)) && nav.walkable(c + IVec2::new(0, d.y))
}

/// The way of the eight nearest to `d`.
fn face(d: Vec2) -> IVec2 {
    let d = d.normalize_or_zero();
    IVec2::new((d.x * 1.3).round() as i32, (d.y * 1.3).round() as i32)
}


/// A whole game to one of the endings, by finger and by key: every act through the screen.
fn play(size: Vec2, keys: bool, acts: &Acts, ending: &str) {
    crate::save::storage::clear();
    let mut live = Live::open(size, keys);
    live.start("New game").unwrap();
    live.play(acts);
    assert_eq!(live.mode(), Mode::Credits);
    assert!(live.story().knows(&format!("seen_{ending}")));
    // and back at the title, the game goes on
    for _ in 0..600 {
        if live.mode() == Mode::Title {
            break;
        }
        let p = crate::credits::button(&live.view());
        live.step(5);
        live.go_on(p);
    }
    let kept = crate::save::read(0).unwrap().story;
    let stop = Vec2::from_array(crate::map::get("square").spawn);
    assert!(kept.map == "square" && (Vec2::from_array(kept.position) + FEET).distance(stop) < 24.0, "after {ending} the save is at {:?} in {}", kept.position, kept.map);
    // off the bus in the square, whether the page stayed open or was opened again
    for again in [false, true] {
        if again {
            live = Live::open(size, keys);
        }
        live.start("Continue").unwrap();
        live.settle().unwrap();
        assert_eq!(live.mode(), Mode::Explore);
        assert_eq!((live.app.world().resource::<CurrentMap>().name.as_str(), live.story().map.as_str()), ("square", "square"), "after {ending}, opened again: {again}");
        assert!(live.feet().distance(stop) < 24.0, "after {ending}, opened again: {again}: at {}, not {stop}", live.feet());
    }
    println!("{ending} at {size}: {} taps, {:.0} s", live.taps, live.frames as f32 * FRAME);
}

#[test]
fn played_by_finger_sideways() {
    play(SIDEWAYS, false, &crate::story::tests::script("quarter"), "quarter");
}

#[test]
fn played_by_finger_upright() {
    play(UPRIGHT, false, &crate::story::tests::script("midnight"), "midnight");
}

#[test]
fn played_with_keys() {
    play(DESKTOP, true, &crate::story::tests::script("hour"), "hour");
}

/// Every way out of every map, tapped all over its picture and its ground with the phone held both ways, from where you come in
/// and from where the map starts: each tap goes by it, or says why not. And walked into with the arrows, along its whole width.
#[test]
fn every_way_out_works_wherever_it_is_tapped() {
    let mut wrong = std::collections::BTreeSet::new();
    let mut tried = 0;
    for (size, keys) in [(SIDEWAYS, false), (UPRIGHT, false), (DESKTOP, true)] {
        crate::save::storage::clear();
        let mut live = Live::open(size, keys);
        live.start("New game").unwrap();
        live.settle().unwrap();
        for name in crate::map::MAP_NAMES {
            let map = crate::map::get(name);
            for exit in &map.exits {
                let back = Vec2::from_array(exit.back);
                let zone = exit.zone();
                let mut fail = |live: &mut Live, how: String| {
                    let gone = live.mode() != Mode::Explore || live.moved(name) || !live.app.world().resource::<StartTalk>().0.is_empty();
                    if !gone {
                        let feet = live.feet();
                        wrong.insert(format!("{name}, {} at {size}: {how} ends at {feet:.0} with nothing happening", exit.door));
                    }
                };
                if keys {
                    let inwards = back - Vec2::new(exit.x, exit.y);
                    let way = face(-inwards);
                    let across = Vec2::new(inwards.y.abs(), inwards.x.abs()).normalize_or_zero();
                    let half = (zone.half_size() * across).length() - 6.0;
                    for k in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                        let from = back + across * half * k;
                        let nav = live.app.world().resource::<NavGrid>().clone();
                        if !live.put(name, from) || !nav.walkable(nav.cell_at(from)) && k != 0.0 {
                            continue;
                        }
                        for _ in 0..60 {
                            if live.mode() != Mode::Explore || live.moved(name) {
                                break;
                            }
                            live.steer(way);
                            live.step(1);
                        }
                        live.steer(IVec2::ZERO);
                        live.step(3);
                        tried += 1;
                        fail(&mut live, format!("the arrows {way} from {from:.0}"));
                    }
                    continue;
                }
                for from in [back, Vec2::from_array(map.spawn)] {
                    let mut points = vec![];
                    live.put(name, from);
                    let w = live.app.world_mut();
                    let picture = w.query::<&ExitSpot>().iter(w).find(|x| x.exit.door == exit.door).and_then(|x| x.rect);
                    for r in picture.into_iter().chain([zone]) {
                        points.extend((0..9).map(|k| r.min + r.size() * (Vec2::new((k % 3) as f32, (k / 3) as f32) * 0.4 + 0.1)));
                    }
                    for p in points {
                        live.put(name, from);
                        // somebody standing before it is tapped instead
                        if !live.on_screen(p) || live.taken_for(p).is_some_and(|g| !matches!(g.aim, Aim::Exit(_))) {
                            continue;
                        }
                        live.tap_world(p);
                        let mut still = 0;
                        while still < 12 && live.mode() == Mode::Explore && !live.moved(name) {
                            let was = live.feet();
                            live.step(1);
                            still = if live.feet().distance(was) < 0.2 { still + 1 } else { 0 };
                        }
                        tried += 1;
                        fail(&mut live, format!("a tap at {p:.0} from {from:.0}"));
                    }
                }
            }
        }
    }
    println!("{tried} ways out tried");
    assert!(tried > 400, "only {tried} tried");
    assert!(wrong.is_empty(), "{} of {tried}:\n{}", wrong.len(), wrong.into_iter().collect::<Vec<_>>().join("\n"));
}

/// Picking up the keyboard shows its marks, and a tap puts them away. The action key does nothing where nothing is in reach.
#[test]
fn the_marks_follow_what_is_in_hand() {
    use crate::keys::Using;
    crate::save::storage::clear();
    let mut live = Live::open(DESKTOP, true);
    live.start("New game").unwrap();
    while live.mode() == Mode::Talk {
        live.key(KeyCode::Space);
    }
    let using = |l: &Live| *l.app.world().resource::<Using>();
    assert_eq!(using(&live), Using::Keys);
    live.tap(Vec2::new(640.0, 360.0));
    assert_eq!(using(&live), Using::Finger);
    live.step(5);
    assert!(live.app.world().resource::<Nearby>().0.is_none());
    live.steer(IVec2::X);
    live.step(1);
    live.steer(IVec2::ZERO);
    assert_eq!(using(&live), Using::Keys);
}

/// A mouse frames the button it is over and marks what on the map it is over, and only a mouse does.
#[test]
fn the_mouse_highlights_what_it_is_over() {
    use crate::keys::Using;
    crate::save::storage::clear();
    let mut live = Live::open(DESKTOP, false);
    while live.app.world().resource::<Title>().button("New game").is_none() {
        live.step(1);
    }
    let button = live.app.world().resource::<Title>().button("New game").unwrap();
    live.hover_ui(button);
    assert_eq!(*live.app.world().resource::<Using>(), Using::Mouse);
    assert_eq!(live.app.world().resource::<Title>().hovered(), Some(0), "the button under the mouse");
    live.start("New game").unwrap();
    while live.mode() != Mode::Explore {
        live.tap_ui(Vec2::ZERO);
    }
    live.step(5);
    let w = live.app.world_mut();
    let (e, feet) = w.query::<(Entity, &Npc)>().iter(w).map(|(e, n)| (e, n.feet)).next().expect("somebody at home");
    let mid = live.camera().1;
    live.hover_ui(feet + Vec2::new(0.0, 12.0) - mid);
    assert_eq!(live.app.world().resource::<Nearby>().0.map(|g| g.aim), Some(Aim::Person(e)), "the person under the mouse");
    live.hover_ui(feet + Vec2::new(0.0, 160.0) - mid);
    live.tap_ui(Vec2::new(0.0, -300.0));
    assert!(live.app.world().resource::<Nearby>().0.is_none(), "a finger marks nothing");
}

/// A finger still down when the last line closes doesn't send you walking to where it was.
#[test]
fn a_finger_held_past_the_last_line_walks_nowhere() {
    crate::save::storage::clear();
    let mut live = Live::open(SIDEWAYS, false);
    live.start("New game").unwrap();
    live.step(5);
    let feet = live.feet();
    for _ in 0..200 {
        if live.mode() == Mode::Explore {
            break;
        }
        // slow taps: most of a second down
        live.press(Vec2::new(200.0, 300.0), 16);
    }
    assert_eq!(live.mode(), Mode::Explore);
    live.step(20);
    assert!(live.feet().distance(feet) < 1.0, "you walked from {feet} to {}", live.feet());
}
