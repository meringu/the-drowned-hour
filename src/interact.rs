//! What a tap is aimed at: a person to talk to, something to look at, a door, or Wren behind you. You walk there and act on
//! arrival. Doors also work by walking into them. On a keyboard, the person or thing in reach that you face is marked with an
//! arrow, and the action key does what a tap on it does. A mouse marks what it is over.

use crate::Mode;
use crate::follow::Follower;
use crate::keys::{Keys, Using};
use crate::map::{CurrentMap, ExitSpot, Npc, ThingSpot, face_towards};
use crate::nav::NavGrid;
use crate::player::{FEET, Player, PointerInput, Route};
use crate::screen::GameCamera;
use crate::story::Story;
use crate::talk::StartTalk;
use crate::ui;
use bevy::{ecs::system::SystemParam, prelude::*};

/// How close you must be to talk to someone or look at something.
pub const REACH: f32 = 30.0;
/// How close a tap on someone or something walks you (well inside `REACH`).
pub const NEAR: f32 = 22.0;
/// Stepping this close to a door goes through it.
pub const EXIT_RADIUS: f32 = 9.0;
/// A tap this far outside a picture still counts as on it.
const FINGER: f32 = 4.0;
/// Walks keep this far from doors they aren't going through.
pub const DOOR_KEEP: f32 = EXIT_RADIUS + 2.0;
/// Facing something makes up for it being this much further away than something else in reach.
const FACED: f32 = 12.0;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aim {
    Person(Entity),
    Thing(Entity),
    Exit(Entity),
    /// Wren, walking with you.
    Wren,
}

/// Where a tap was aimed, and the spot to walk to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goal {
    pub aim: Aim,
    pub at: Vec2,
}

#[derive(SystemParam)]
pub struct Targets<'w, 's> {
    story: Res<'w, Story>,
    people: Query<'w, 's, (Entity, &'static Npc)>,
    things: Query<'w, 's, (Entity, &'static ThingSpot)>,
    exits: Query<'w, 's, (Entity, &'static ExitSpot)>,
    wren: Query<'w, 's, &'static Follower>,
}

impl Targets<'_, '_> {
    /// Where the doors are, but for the one being walked to.
    pub fn doors_but(&self, goal: Option<Goal>) -> Vec<Vec2> {
        self.exits
            .iter()
            .filter(|(e, _)| goal.is_none_or(|g| g.aim != Aim::Exit(*e)))
            .map(|(_, x)| Vec2::new(x.exit.x, x.exit.y))
            .collect()
    }

    /// What's under a tap at `p` (world), nearest first. People are hit anywhere on their sprite, with a little to spare
    /// for a finger; things on their sprite or close to their spot.
    pub fn pick(&self, p: Vec2) -> Option<Goal> {
        let body = |feet: Vec2| Rect::new(feet.x - 11.0, feet.y - 4.0, feet.x + 11.0, feet.y + 30.0);
        // somebody big (in bed) is wider than a person: all of their picture counts
        let bulk = |feet: Vec2, width: f32| {
            let more = (width - 32.0).max(0.0);
            let b = body(feet);
            Rect::new(b.min.x - more / 2.0, b.min.y, b.max.x + more / 2.0, b.max.y + more / 2.0)
        };
        let middle = |n: &Npc| (n.feet + Vec2::new(0.0, n.up + 12.0)).distance(p);
        let person = self
            .people
            .iter()
            .filter(|(_, n)| !Story::overlay(&n.name))
            .filter(|(_, n)| bulk(n.feet + Vec2::Y * n.up, n.width).contains(p))
            .min_by(|a, b| middle(a.1).total_cmp(&middle(b.1)));
        if let Some((e, n)) = person {
            return Some(Goal { aim: Aim::Person(e), at: n.feet });
        }
        if let Some(w) = self.wren.iter().find(|w| body(w.feet).contains(p)) {
            return Some(Goal { aim: Aim::Wren, at: w.feet });
        }
        // how well a tap fits a thing: 0 in the middle of its picture (or on its spot), 24 at the picture's edge, more on
        // the ground before it or a finger's width outside
        let fit = |t: &ThingSpot| -> Option<f32> {
            let spot = t.at.distance(p);
            let Some(r) = t.picture else {
                return (spot <= 24.0).then_some(spot);
            };
            if r.contains(p) {
                let off = (p - r.center()).abs() / r.half_size();
                return Some((24.0 * off.max_element()).min(spot));
            }
            let outside = r.inflate(FINGER).contains(p) || r.union_point(t.at).contains(p);
            (outside || spot <= 10.0).then(|| 24.0 + p.clamp(r.min, r.max).distance(p))
        };
        let thing = self
            .things
            .iter()
            .filter(|(_, t)| self.story.tappable(&t.name))
            .filter_map(|(e, t)| fit(t).map(|f| (e, t, f)))
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let look = thing.map(|(e, t, f)| {
            (Goal { aim: Aim::Thing(e), at: t.at }, f)
        });
        if let Some((goal, _)) = look.filter(|(_, f)| *f <= 24.0) {
            return Some(goal);
        }
        for (e, x) in &self.exits {
            let spot = Vec2::new(x.exit.x, x.exit.y);
            if spot.distance(p) <= 16.0 || x.rect.is_some_and(|r| r.inflate(FINGER).contains(p)) {
                return Some(Goal { aim: Aim::Exit(e), at: spot });
            }
        }
        look.map(|(goal, _)| goal)
    }

    /// What the action key is for, with your feet here and facing this way: the nearest person or thing in
    /// reach, the one faced before one a little nearer.
    pub fn near(&self, feet: Vec2, facing: Vec2) -> Option<Goal> {
        let people = self
            .people
            .iter()
            .filter(|(_, n)| !Story::overlay(&n.name))
            .map(|(e, n)| Goal { aim: Aim::Person(e), at: n.feet });
        let things = self
            .things
            .iter()
            .filter(|(_, t)| self.story.tappable(&t.name))
            .map(|(e, t)| Goal { aim: Aim::Thing(e), at: t.at });
        let far = |g: &Goal| g.at.distance(feet) - FACED * facing.dot((g.at - feet).normalize_or_zero());
        people.chain(things).filter(|g| g.at.distance(feet) <= REACH).min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Where the mark over something goes: above a head, or the top of a picture that isn't too tall.
    fn over(&self, goal: Goal) -> Vec2 {
        let head = |feet: Vec2, width: f32| feet + Vec2::new(0.0, 32.0 + (width - 32.0).max(0.0) / 2.0);
        match goal.aim {
            Aim::Person(e) => self.people.get(e).map(|(_, n)| head(n.feet + Vec2::Y * n.up, n.width)),
            Aim::Thing(e) => self.things.get(e).map(|(_, t)| {
                let top = t.picture.map_or(goal.at.y, |r| r.max.y);
                Vec2::new(goal.at.x, top.clamp(goal.at.y + 10.0, goal.at.y + 44.0))
            }),
            Aim::Wren => Ok(self.wren.iter().next().map_or(goal.at, |w| head(w.feet, 32.0))),
            Aim::Exit(_) => Ok(goal.at),
        }
        .unwrap_or(goal.at)
    }
}

/// What the action key is for now, on a keyboard.
#[derive(Resource, Default)]
pub struct Nearby(pub Option<Goal>);

/// The mark over it, and what it was drawn for.
#[derive(Component)]
struct Mark(Aim);

pub struct InteractPlugin;

impl Plugin for InteractPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Nearby>().add_systems(
            Update,
            (act, arrive, step_on)
                .chain()
                .after(crate::player::Walked)
                .run_if(in_state(Mode::Explore)),
        );
        app.add_systems(Update, mark.after(step_on));
    }
}

/// The action key: as if what is marked had been tapped and walked up to. With a mouse, what it is over is marked.
#[allow(clippy::too_many_arguments)]
fn act(
    keys: Keys,
    using: Res<Using>,
    targets: Targets,
    pointer: PointerInput,
    camera: Single<(&Camera, &GlobalTransform), With<GameCamera>>,
    player: Single<(&Transform, &mut Route), With<Player>>,
    mut nearby: ResMut<Nearby>,
) {
    let (transform, mut route) = player.into_inner();
    let feet = transform.translation.truncate() + FEET;
    let (camera, at) = *camera;
    nearby.0 = match *using {
        Using::Keys => targets.near(feet, route.facing),
        Using::Mouse => pointer.over().and_then(|p| crate::screen::window_to_world(camera, at, p)).and_then(|p| targets.pick(p)),
        Using::Finger => None,
    };
    if keys.act() && using.keys() && nearby.0.is_some() {
        route.points.clear();
        route.goal = nearby.0;
    }
}

/// Keep the mark over what the action key (or a click) is for: a small gold arrow, bobbing.
fn mark(
    mut commands: Commands,
    time: Res<Time>,
    mode: Res<State<Mode>>,
    nearby: Res<Nearby>,
    targets: Targets,
    mut marks: Query<(Entity, &Mark, &mut Transform)>,
) {
    let goal = nearby.0.filter(|_| *mode.get() == Mode::Explore);
    let at = goal.map(|g| {
        let bob = ((time.elapsed_secs() * 2.0) as i32 % 2) as f32;
        // over the map, under the interface
        (targets.over(g) + Vec2::new(0.0, 6.0 + bob)).round().extend(400.0)
    });
    let mut there = false;
    for (e, m, mut t) in &mut marks {
        match at {
            Some(at) if goal.is_some_and(|g| g.aim == m.0) => {
                t.translation = at;
                there = true;
            }
            _ => commands.entity(e).despawn(),
        }
    }
    if let (Some(goal), Some(at), false) = (goal, at, there) {
        let holder = commands.spawn((Mark(goal.aim), Transform::from_translation(at), Visibility::default())).id();
        // an arrow pointing down, its tip at the holder
        for (dy, w) in [(6.0, 7.0), (4.0, 5.0), (2.0, 3.0), (0.0, 1.0)] {
            commands.spawn((Sprite::from_color(ui::GOLD, Vec2::new(w, 2.0)), Transform::from_xyz(0.0, dy, 0.0), ChildOf(holder)));
        }
    }
}

/// Act on what you walked up to.
#[allow(clippy::too_many_arguments)]
fn arrive(
    player: Single<(&Transform, &mut Route), With<Player>>,
    mut people: Query<(&Npc, &Children)>,
    mut bodies: Query<&mut Sprite, With<crate::map::Body>>,
    things: Query<&ThingSpot>,
    exits: Query<&ExitSpot>,
    asset_server: Res<AssetServer>,
    mut talk: ResMut<StartTalk>,
    mut acts: Acts,
) {
    let (transform, mut route) = player.into_inner();
    let Some(goal) = route.goal else {
        return;
    };
    if !route.points.is_empty() {
        return;
    }
    let feet = transform.translation.truncate() + FEET;
    // a door you stand on is step_on's to open, and it needs the goal to know it was tapped
    if matches!(goal.aim, Aim::Exit(_)) && feet.distance(goal.at) <= EXIT_RADIUS {
        return;
    }
    route.goal = None;
    if feet.distance(goal.at) > REACH {
        return;
    }
    match goal.aim {
        Aim::Person(e) => {
            let Ok((npc, children)) = people.get_mut(e) else {
                return;
            };
            if let Some(turned) = face_towards(npc, feet) {
                for &c in children {
                    if let Ok(mut sprite) = bodies.get_mut(c) {
                        sprite.image = asset_server.load(turned.clone());
                    }
                }
            }
            talk.0.extend(acts.story.talk(&npc.name));
        }
        Aim::Thing(e) => {
            if let Ok(t) = things.get(e) {
                talk.0.extend(acts.story.look(&t.name));
            }
        }
        Aim::Wren => talk.0.extend(acts.story.talk("wren")),
        Aim::Exit(e) => {
            if let Ok(x) = exits.get(e) {
                acts.go(x, feet, &mut talk);
            }
        }
    }
}

#[derive(SystemParam)]
pub struct Acts<'w> {
    story: Res<'w, Story>,
    nav: Res<'w, NavGrid>,
    current: Res<'w, CurrentMap>,
}

impl Acts<'_> {
    /// Try a door: through it, or a word about it (it is shut, or a long way) and a step back towards the middle of the map.
    fn go(&mut self, x: &ExitSpot, feet: Vec2, talk: &mut StartTalk) -> Option<Vec2> {
        let steps = self.story.door(&x.exit.door);
        let through = matches!(steps.first(), Some(crate::story::Step::Walk(_)));
        talk.0.extend(steps);
        if through {
            return None;
        }
        let back = (self.current.size / 2.0 - feet).normalize_or_zero() * 24.0;
        let to = feet + back;
        Some(if self.nav.walkable(self.nav.cell_at(to)) { to } else { feet })
    }
}

/// Whether a walk ending at `end` is a walk to the door at `door`.
fn heads_through(door: Vec2, end: Vec2) -> bool {
    door.distance(end) <= EXIT_RADIUS * 3.0
}

/// Walking onto a door goes through it.
fn step_on(
    player: Single<(&Transform, &mut Route), With<Player>>,
    exits: Query<(Entity, &ExitSpot)>,
    mut inside: Local<Option<Vec2>>,
    mut talk: ResMut<StartTalk>,
    mut acts: Acts,
) {
    let (transform, mut route) = player.into_inner();
    let feet = transform.translation.truncate() + FEET;
    let here = exits
        .iter()
        .find(|(_, x)| Vec2::new(x.exit.x, x.exit.y).distance(feet) <= EXIT_RADIUS);
    let spot = here.map(|(_, x)| Vec2::new(x.exit.x, x.exit.y));
    // a tapped walk only goes through the door it was tapped to, not one it passes on the way
    let passing = |door: Vec2| route.points.last().is_some_and(|end| !heads_through(door, *end));
    // only on stepping in, so arriving next to a door (or being turned back) doesn't loop
    // (or on tapping the door already stood on)
    let tapped = here.is_some_and(|(e, _)| route.points.is_empty() && route.goal.is_some_and(|g| g.aim == Aim::Exit(e)));
    if let Some((_, x)) = here
        && (tapped || *inside != spot && !passing(Vec2::new(x.exit.x, x.exit.y)))
    {
        route.goal = None;
        route.points.clear();
        if let Some(back) = acts.go(x, feet, &mut talk) {
            route.points = vec![back];
        }
    }
    *inside = spot;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{MAP_NAMES, get};
    use bevy::ecs::system::SystemState;

    /// The town at every quarter of an ordinary hour, and of one in which you are worked against.
    fn hours() -> Vec<Story> {
        let mut out = vec![];
        for crossed in [false, true] {
            for name in MAP_NAMES {
                for now in [3, 5, 12, 24, 36, 50] {
                    let mut story = Story { hour: 3, now, map: name.to_string(), ..Default::default() };
                    if crossed {
                        story.ever.insert("crossed".into());
                    }
                    if now == 24 {
                        story.flags.insert("unlocked".into());
                    }
                    out.push(story);
                }
            }
        }
        out
    }

    /// A map as the game spawns it, with its walking grid.
    fn spawned(story: &Story) -> (App, NavGrid) {
        let map = get(&story.map);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Image>().insert_resource(story.clone());
        let world = app.world_mut();
        let mut nav = NavGrid::for_size(Vec2::new(map.width, map.height));
        let mut spawn = SystemState::<(Commands, Res<AssetServer>)>::new(world);
        {
            let (mut commands, assets) = spawn.get_mut(world).unwrap();
            crate::map::objects::spawn(&mut commands, &assets, &mut nav, &story.map, map, story);
        }
        spawn.apply(world);
        (app, nav)
    }

    /// Nine taps over each picture (a person, a thing to look at, a door) pick that one, and lead near enough to act.
    #[test]
    fn a_tap_on_a_picture_picks_what_it_shows() {
        let mut wrong = std::collections::BTreeSet::new();
        for story in hours() {
            let (name, map) = (story.map.clone(), get(&story.map));
            let (mut app, nav) = spawned(&story);
            let world = app.world_mut();
            let mut state = SystemState::<(Targets, Query<&Npc>, Query<&ThingSpot>, Query<&ExitSpot>)>::new(world);
            let (targets, npcs, things, exits) = state.get(world).unwrap();
            let hit = |p: Vec2| match targets.pick(p).map(|g| g.aim) {
                Some(Aim::Person(e)) => format!("person {}", npcs.get(e).unwrap().name),
                Some(Aim::Thing(e)) => format!("thing {}", things.get(e).unwrap().name),
                Some(Aim::Exit(e)) => format!("door {}", exits.get(e).unwrap().exit.door),
                Some(Aim::Wren) => "Wren".into(),
                None => "nothing".into(),
            };
            let from = Vec2::from_array(map.spawn);
            let mut check = |r: Rect, want: String| {
                let mut got = vec![];
                for (i, j) in (0..9).map(|k| (k % 3, k / 3)) {
                    let p = r.min + r.size() * (Vec2::new(i as f32, j as f32) * 0.3 + 0.2);
                    let Some(goal) = targets.pick(p) else {
                        got.push("nothing".to_string());
                        continue;
                    };
                    let what = hit(p);
                    let near = nav.reach(from, goal.at, NEAR).is_some_and(|(c, _)| nav.centre(c).distance(goal.at) <= REACH);
                    if !near && !what.starts_with("door") {
                        wrong.insert(format!("{name}: a tap on {what} at {p} walks nowhere near it"));
                    }
                    got.push(what);
                }
                // (somebody standing in front of something is what you see, and what you tap)
                let ok = |g: &String| *g == want || !want.starts_with("person") && g.starts_with("person");
                if got.iter().filter(|g| ok(g)).count() < 6 || !ok(&got[4]) {
                    wrong.insert(format!("{name}: taps on {want} get {got:?}"));
                }
            };
            let body = |feet: Vec2| Rect::new(feet.x - 9.0, feet.y, feet.x + 9.0, feet.y + 26.0);
            let spot = |at: Vec2| Rect::from_center_size(at, Vec2::splat(16.0));
            for n in npcs.iter().filter(|n| !Story::overlay(&n.name)) {
                check(body(n.feet + Vec2::Y * n.up), format!("person {}", n.name));
            }
            for t in things.iter().filter(|t| story.tappable(&t.name)) {
                check(t.picture.unwrap_or(spot(t.at)), format!("thing {}", t.name));
            }
            for x in &exits {
                check(x.rect.unwrap_or(spot(Vec2::new(x.exit.x, x.exit.y))), format!("door {}", x.exit.door));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.into_iter().collect::<Vec<_>>().join("\n"));
    }

    /// Everything to talk to or look at can be had with the action key: somewhere you can walk to, facing it, it is what is
    /// marked, however close together things stand.
    #[test]
    fn the_action_key_gets_everything() {
        let mut wrong = std::collections::BTreeSet::new();
        for story in hours() {
            let (name, map) = (story.map.clone(), get(&story.map));
            let (mut app, nav) = spawned(&story);
            let world = app.world_mut();
            let mut state = SystemState::<Targets>::new(world);
            let targets = state.get(world).unwrap();
            let mut left: Vec<(Aim, Vec2, String)> = vec![];
            left.extend(targets.people.iter().filter(|(_, n)| !Story::overlay(&n.name)).map(|(e, n)| (Aim::Person(e), n.feet, n.name.clone())));
            left.extend(targets.things.iter().filter(|(_, t)| story.tappable(&t.name)).map(|(e, t)| (Aim::Thing(e), t.at, t.name.clone())));
            let mut seen = std::collections::HashSet::new();
            let mut open: Vec<IVec2> = nav.nearest_walkable(nav.cell_at(Vec2::from_array(map.spawn))).into_iter().collect();
            while let Some(cell) = open.pop() {
                if nav.walkable(cell) && seen.insert(cell) {
                    open.extend([IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y].map(|d| cell + d));
                }
            }
            for &cell in &seen {
                let feet = nav.centre(cell);
                left.retain(|(aim, at, _)| {
                    at.distance(feet) > REACH || targets.near(feet, (*at - feet).normalize_or_zero()).is_none_or(|g| g.aim != *aim)
                });
            }
            wrong.extend(left.into_iter().map(|(_, at, what)| format!("{name}: {what} at {at}")));
        }
        assert!(wrong.is_empty(), "the action key never gets:\n{}", wrong.into_iter().collect::<Vec<_>>().join("\n"));
    }

    /// Everything on the maps to look at has something to say, at any time, and a picture to tap. These few are a part of
    /// something bigger: a tap near their spot looks.
    #[test]
    fn everything_to_look_at_has_a_picture_and_a_line() {
        const PLACES: &[&str] = &["yard/office_window", "yard/wheel", "foot/wall"];
        for story in hours() {
            let map = get(&story.map);
            for t in &map.things {
                let what = format!("{}/{}", story.map, t.name);
                assert!(!story.look(&t.name).is_empty(), "nothing to say about {what}");
                let picture = crate::map::objects::picture_rect(map, &t.name, Vec2::new(t.x, t.y));
                assert!(picture.is_some() || PLACES.contains(&what.as_str()), "no picture to tap for {what}");
            }
        }
    }
}
