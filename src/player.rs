use crate::Mode;
use crate::interact::{Aim, DOOR_KEEP, Goal, Targets};
use crate::keys::Keys;
use crate::map::{CurrentMap, MapBuilt};
use crate::nav::NavGrid;
use crate::screen::{self, GameCamera};
use crate::story::Story;
use crate::z::ZSync;
use bevy::{ecs::system::SystemParam, prelude::*, sprite::Anchor};
use bevy_rapier2d::prelude::*;

pub const WALKING_SPEED: f32 = 75.0;
/// While a finger or button is held, the route is redrawn this often as it moves.
const REROUTE_SECONDS: f32 = 0.15;
/// A waypoint counts as reached within this many pixels.
const ARRIVED: f32 = 1.5;
/// Give up on a route when walking into something for this long.
const STUCK_SECONDS: f32 = 0.4;

/// Your sprites: `inspector_<direction>.png` standing, `inspector_walk.png` walking (an 8-direction PixelLab
/// character, like Wren).
pub const SPRITES: &str = "textures/town/characters/inspector";
/// The sprites have three empty rows under the soles; this puts the soles on the feet.
const SOLE: f32 = 3.0;
pub const SPRITE_WIDTH: f32 = 12.0;
pub const SPRITE_HEIGHT: f32 = 23.0;
/// The feet: the walking collider's centre, relative to the player's position.
pub const FEET: Vec2 = Vec2::new(0.0, (SPRITE_WIDTH - SPRITE_HEIGHT) / 2.0);
/// How far the player's position is above the feet.
pub const FEET_ABOVE: f32 = (SPRITE_HEIGHT - SPRITE_WIDTH) / 2.0;
/// Smaller than the body: routes are planned to pass things with this much room (see `nav::ROUTE_ROOM`).
const FEET_RADIUS: f32 = crate::nav::ROUTE_ROOM;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LastTap>().add_systems(Startup, setup.after(MapBuilt)).add_systems(
            Update,
            (
                let_go.run_if(not(in_state(Mode::Explore))),
                pointer.run_if(in_state(Mode::Explore)),
                walk,
                animate,
                on_the_bus,
            )
                .chain()
                .in_set(Walked),
        );
    }
}

/// Runs once you have moved this frame.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Walked;

#[derive(Component)]
pub struct Player;

/// Where you are walking to, as world-space waypoints for the feet (the next one last).
#[derive(Component, Default)]
pub struct Route {
    pub points: Vec<Vec2>,
    /// What the walk is for: someone to talk to, a door...
    pub goal: Option<Goal>,
    /// The way you last walked, for what the action key is aimed at.
    pub facing: Vec2,
    stuck: f32,
    /// The finger that is down went down on the map, so holding it leads you. One that went down on a talk
    /// and is still there when it closes doesn't.
    led: bool,
}

/// Where the last tap landed in the world and what it was taken for (a person, a thing, the ground...), so that the
/// playthrough test (src/live.rs) can tell a tap that didn't take from one that missed.
#[derive(Resource, Default)]
pub struct LastTap(pub Vec2, pub &'static str);

/// Which way your sprite faces, and how long you have been walking.
#[derive(Component)]
pub struct Pose {
    dir: &'static str,
    shown: &'static str,
    walked: f32,
}

/// Where your feet go when a saved game is loaded on `map`: where they were, moved to the nearest free spot
/// if that is blocked (the map may have changed under the save), the map's spawn if off the map, and stepped off a
/// door (to where you stand after coming in by it) so loading never walks you through one.
pub fn restore_feet(position: [f32; 2], map: &str, nav: &NavGrid) -> Vec2 {
    let data = crate::map::get(map);
    let size = Vec2::new(data.width, data.height);
    let mut feet = Vec2::from_array(position) + FEET;
    if feet.cmplt(Vec2::ZERO).any() || feet.cmpge(size).any() {
        feet = Vec2::from_array(data.spawn);
    }
    let free = |feet: Vec2| {
        nav.nearest_walkable(nav.cell_at(feet)).map_or(feet, |c| if c == nav.cell_at(feet) { feet } else { nav.centre(c) })
    };
    let mut feet = free(feet);
    for _ in 0..8 {
        let Some(exit) = data.exits.iter().find(|e| e.zone().inflate(DOOR_KEEP).contains(feet)) else {
            break;
        };
        feet = free(Vec2::from_array(exit.back));
    }
    feet
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    story: Res<Story>,
    current: Res<CurrentMap>,
    nav: Res<NavGrid>,
) {
    // still on the bus: it only ever stops in one place
    let feet = if story.is("up") { restore_feet(story.position, &current.name, &nav) } else { Vec2::from_array(crate::map::get(&current.name).spawn) };
    commands
        .spawn((
            Player,
            Route::default(),
            Transform::from_translation((feet - FEET).extend(0.0)),
            Visibility::default(),
            RigidBody::Dynamic,
            GravityScale(0.0),
            LockedAxes::ROTATION_LOCKED,
            Velocity::default(),
            // This collider can be used to detect collisions with the full height of the player
            Collider::capsule(
                Vec2::new(0.0, (SPRITE_HEIGHT - SPRITE_WIDTH) / 2.0),
                Vec2::new(0.0, (SPRITE_WIDTH - SPRITE_HEIGHT) / 2.0),
                SPRITE_WIDTH / 2.0,
            ),
            Sensor,
        ))
        .with_children(|parent| {
            parent.spawn((
                Sprite::from_image(asset_server.load(format!("{SPRITES}_south.png"))),
                Anchor::BOTTOM_CENTER,
                Transform::from_translation((FEET - Vec2::new(0.0, SOLE)).extend(0.0)),
                Pose { dir: "south", shown: "south", walked: 0.0 },
                ZSync(-SPRITE_HEIGHT / 2.0),
            ));
            // This collider is used for collision when walking
            parent.spawn((
                Collider::ball(FEET_RADIUS),
                Transform::from_translation(FEET.extend(0.0)),
            ));
        });
}

#[derive(SystemParam)]
pub struct PointerInput<'w, 's> {
    window: Single<'w, 's, &'static Window>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    touches: Res<'w, Touches>,
}

impl PointerInput<'_, '_> {
    /// Where the mouse is over the window.
    pub fn over(&self) -> Option<Vec2> {
        self.window.cursor_position()
    }

    /// Where the first finger or the held mouse button is (logical window pixels), and whether it went
    /// down this frame.
    pub fn held(&self) -> Option<(Vec2, bool)> {
        // a quick tap can go down and up between two frames, so it is only ever "just pressed"
        if let Some(t) = self.touches.iter_just_pressed().next() {
            Some((t.position(), true))
        } else if let Some(t) = self.touches.iter().next() {
            Some((t.position(), false))
        } else if self.mouse.pressed(MouseButton::Left)
            || self.mouse.just_pressed(MouseButton::Left)
        {
            Some((
                self.window.cursor_position()?,
                self.mouse.just_pressed(MouseButton::Left),
            ))
        } else {
            None
        }
    }
}

/// Away from the map (a talk, the notebook), no finger leads you.
fn let_go(mut player: Single<&mut Route, With<Player>>) {
    player.led = false;
}

/// Tap, click or hold somewhere to walk there. A tap on someone or something walks up to it.
#[allow(clippy::too_many_arguments)]
fn pointer(
    time: Res<Time>,
    input: PointerInput,
    targets: Targets,
    camera: Single<(&Camera, &GlobalTransform), With<GameCamera>>,
    nav: Res<NavGrid>,
    player: Single<(&Transform, &mut Route), With<Player>>,
    mut tapped: ResMut<LastTap>,
    (hud, view): (Res<crate::ui::Hud>, Res<crate::ui::View>),
    // seconds since the last reroute, and the cell it went to
    mut last: Local<(f32, Option<IVec2>)>,
) {
    let (since, last_target) = &mut *last;
    let Some((point, just)) = input.held() else {
        *last_target = None;
        return;
    };
    *since += time.delta_secs();
    let (camera, cam_transform) = *camera;
    let Some(target) = screen::window_to_world(camera, cam_transform, point) else {
        return;
    };
    let (transform, mut route) = player.into_inner();
    if just && crate::ui::to_view(point, camera, &view).is_some_and(|p| hud.button_at(p).is_some()) {
        route.led = false;
        return;
    }
    if just {
        route.led = true;
    } else if !route.led {
        return;
    }
    let cell = nav.cell_at(target);
    if !just && (*since < REROUTE_SECONDS || *last_target == Some(cell)) {
        return;
    }
    *since = 0.0;
    *last_target = Some(cell);
    let feet = transform.translation.truncate() + FEET;
    route.goal = if just { targets.pick(target) } else { route.goal };
    if just {
        let aim = route.goal.map_or("ground", |g| match g.aim {
            crate::interact::Aim::Person(_) => "person",
            crate::interact::Aim::Thing(_) => "thing",
            crate::interact::Aim::Exit(_) => "exit",
            crate::interact::Aim::Wren => "wren",
        });
        *tapped = LastTap(target, aim);
    }
    let walk = |nav: &NavGrid| match route.goal {
        // walk up to whoever or whatever was tapped, on the near side, even when they stand where nobody can
        // get right next to them (behind a counter)
        Some(Goal { aim: Aim::Person(_) | Aim::Thing(_) | Aim::Wren, at }) => nav.route_near(feet, at, crate::interact::NEAR),
        Some(g) => nav.route(feet, g.at),
        None => nav.route(feet, target),
    };
    // pass other doors by rather than stepping through them; if that leaves no way, walk anyway
    let doors = targets.doors_but(route.goal);
    let mut points = walk(&nav.avoiding(&doors, DOOR_KEEP, feet));
    if points.is_empty() {
        points = walk(&nav);
    }
    route.points = points;
    route.points.reverse();
    route.stuck = 0.0;
}

fn walk(
    time: Res<Time>,
    keys: Keys,
    mode: Res<State<Mode>>,
    player: Single<(&Transform, &mut Route, &mut Velocity), With<Player>>,
) {
    let (transform, mut route, mut velocity) = player.into_inner();
    if *mode.get() != Mode::Explore {
        velocity.linear = Vec2::ZERO;
        return;
    }
    let way = keys.walk();
    if way != Vec2::ZERO {
        // the keys take over from a tapped walk, and from what it was for
        route.points.clear();
        route.goal = None;
        route.facing = way;
        velocity.linear = way * WALKING_SPEED;
        return;
    }

    let feet = transform.translation.truncate() + FEET;
    while route
        .points
        .last()
        .is_some_and(|p| p.distance(feet) <= ARRIVED)
    {
        route.points.pop();
    }
    let Some(&next) = route.points.last() else {
        velocity.linear = Vec2::ZERO;
        return;
    };
    let dt = time.delta_secs();
    // slow down for the last step so you don't overshoot it
    let speed = WALKING_SPEED.min(next.distance(feet) / dt.max(1e-3));
    let wanted = (next - feet).normalize() * speed;
    // walking into something: the body moved much less than asked last frame
    let moving = velocity.linear.length();
    if moving > 0.0 && moving < speed * 0.25 {
        route.stuck += dt;
    } else {
        route.stuck = 0.0;
    }
    if route.stuck > STUCK_SECONDS {
        route.points.clear();
        velocity.linear = Vec2::ZERO;
        return;
    }
    route.facing = wanted.normalize_or(route.facing);
    velocity.linear = wanted;
}

#[allow(clippy::too_many_arguments)]
/// You can't be seen until you have stepped off the bus.
fn on_the_bus(story: Res<Story>, mut player: Single<&mut Visibility, With<Player>>) {
    player.set_if_neq(if story.is("off") || story.is("up") { Visibility::Inherited } else { Visibility::Hidden });
}

fn animate(
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut walk_layout: Local<Option<Handle<TextureAtlasLayout>>>,
    player: Single<(&Velocity, &Children), With<Player>>,
    mut sprites: Query<(&mut Pose, &mut Sprite)>,
) {
    let (velocity, children) = player.into_inner();
    let velocity = velocity.linear;
    for &child in children {
        let Ok((mut pose, mut sprite)) = sprites.get_mut(child) else {
            continue;
        };
        if velocity.length() > 1.0 {
            pose.dir = crate::follow::direction(velocity);
            pose.walked += time.delta_secs();
        } else {
            pose.walked = 0.0;
        }
        let (dir, walked) = (pose.dir, pose.walked);
        crate::follow::show(SPRITES, dir, walked, &mut pose.shown, &mut sprite, &asset_server, &mut layouts, &mut walk_layout);
    }
}
