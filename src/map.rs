//! Maps: the town, the dam and the rooms behind their doors. One is loaded at a time; going through a door swaps it.

mod data;
pub(crate) mod objects;

pub use data::{Exit, MAP_NAMES, MAPS, MapData, Thing, get};
pub use objects::{Body, DIRECTIONS, ExitSpot, Npc, ThingSpot, block, body_sprite, face_towards};

use crate::nav::NavGrid;

/// Maps are laid out in tiles of this many pixels (the `blocked` rows have one character per tile).
pub const TILE: f32 = 16.0;
use crate::player::{self, Player};
use crate::save::SaveNow;
use crate::story::Story;
use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

/// The map being played and its size in pixels.
#[derive(Resource, Debug, Clone)]
pub struct CurrentMap {
    pub name: String,
    pub size: Vec2,
}

/// Everything that belongs to the loaded map, removed when it changes.
#[derive(Component)]
pub struct MapEntity;

/// Go to a map, with your feet at `feet`.
#[derive(Message, Clone)]
pub struct GoTo {
    pub map: String,
    pub feet: Vec2,
}

/// Ask for the loaded map's people to be placed again (the story moved someone).
#[derive(Message)]
pub struct Recast;

/// Runs at startup once the map and its walking grid exist.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct MapBuilt;

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(NavGrid::new(1, 1))
            .insert_resource(CurrentMap {
                name: String::new(),
                size: Vec2::ONE,
            })
            .add_message::<GoTo>()
            .add_message::<Recast>()
            .configure_sets(Startup, MapBuilt)
            .add_systems(Startup, first_map.before(MapBuilt))
            .add_systems(Update, (go_to, objects::recast).chain())
            .add_systems(Update, (objects::turn, objects::flow));
    }
}

fn first_map(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut nav: ResMut<NavGrid>,
    mut current: ResMut<CurrentMap>,
    story: Res<Story>,
) {
    load(&mut commands, &asset_server, &mut nav, &mut current, &story.map, &story);
}

fn load(
    commands: &mut Commands,
    asset_server: &AssetServer,
    nav: &mut NavGrid,
    current: &mut CurrentMap,
    name: &str,
    story: &Story,
) {
    let map = get(name);
    *current = CurrentMap {
        name: if MAPS.contains_key(name) { name } else { "square" }.to_string(),
        size: Vec2::new(map.width, map.height),
    };
    *nav = NavGrid::for_size(Vec2::new(map.width, map.height));
    objects::spawn(commands, asset_server, nav, &current.name, map, story);
    edges(commands, current.size);
}

#[allow(clippy::too_many_arguments)]
fn go_to(
    mut requests: MessageReader<GoTo>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut nav: ResMut<NavGrid>,
    mut current: ResMut<CurrentMap>,
    mut story: ResMut<Story>,
    old: Query<Entity, With<MapEntity>>,
    player: Single<(&mut Transform, &mut player::Route, &mut Velocity), With<Player>>,
    mut save: MessageWriter<SaveNow>,
) {
    let Some(GoTo { map, feet }) = requests.read().last().cloned() else {
        return;
    };
    for e in &old {
        commands.entity(e).despawn();
    }
    story.map = map.clone();
    load(&mut commands, &asset_server, &mut nav, &mut current, &map, &story);
    let (mut transform, mut route, mut velocity) = player.into_inner();
    transform.translation = (feet - player::FEET).extend(transform.translation.z);
    *route = player::Route::default();
    velocity.linear = Vec2::ZERO;
    story.position = (feet - player::FEET).to_array();
    save.write(SaveNow);
}

/// Walls just outside the map so you can't walk off it.
fn edges(commands: &mut Commands, size: Vec2) {
    let (w, h, t) = (size.x / 2.0, size.y / 2.0, 8.0);
    for (x, y, hx, hy) in [
        (w, -t, w, t),
        (w, size.y + t, w, t),
        (-t, h, t, h),
        (size.x + t, h, t, h),
    ] {
        commands.spawn((
            MapEntity,
            Transform::from_xyz(x, y, 0.0),
            RigidBody::Fixed,
            Collider::cuboid(hx, hy),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(map: &MapData) -> NavGrid {
        let mut nav = NavGrid::for_size(Vec2::new(map.width, map.height));
        objects::block(map, &mut nav, &|_| true);
        nav
    }

    #[test]
    fn every_map_file_matches_its_size() {
        for name in MAP_NAMES {
            let map = get(name);
            assert_eq!(map.blocked.len() as f32, map.height / TILE, "{name}");
            assert!(
                map.blocked
                    .iter()
                    .all(|r| r.len() as f32 == map.width / TILE),
                "{name}"
            );
        }
    }

    #[test]
    fn every_sprite_a_map_names_exists() {
        for name in MAP_NAMES {
            let map = get(name);
            let sprites = map.objects.iter().map(|o| &o.sprite);
            for path in sprites
                .chain(map.people.iter().chain(&map.extras).map(|p| &p.sprite))
                .chain([&map.ground])
                .chain(map.dark.as_ref())
            {
                assert!(
                    std::path::Path::new("assets").join(path).exists(),
                    "{name}: {path}"
                );
            }
        }
    }

    #[test]
    fn it_is_night_outside_and_in_the_gallery() {
        for name in MAP_NAMES {
            let outside = matches!(*name, "square" | "lane" | "yard" | "bank" | "foot" | "top" | "gallery");
            assert_eq!(get(name).dark.is_some(), outside, "{name}");
        }
    }

    /// Everybody and everything the story puts on a map has a place there, at every minute, whoever is about.
    #[test]
    fn everyone_the_story_names_has_a_place() {
        for crossed in [false, true] {
            for name in MAP_NAMES {
                let map = get(name);
                let mut story = Story { hour: 3, map: name.to_string(), ..Default::default() };
                if crossed {
                    story.ever.insert("crossed".into());
                }
                for flags in [vec![], vec!["handle"], vec!["unlocked"], vec!["cellar"]] {
                    story.flags = flags.into_iter().map(String::from).collect();
                    for now in crate::story::START..crate::story::BREAKS {
                        story.now = now;
                        for who in story.cast(name) {
                            assert!(map.people.iter().chain(&map.extras).any(|p| p.name == who), "{name}: no place for {who}");
                        }
                    }
                }
            }
        }
    }

    /// A spot to look at on top of a door would take the tap meant for the door.
    #[test]
    fn no_look_spot_sits_on_a_door() {
        for name in MAP_NAMES {
            let map = get(name);
            for t in &map.things {
                for e in &map.exits {
                    let d = Vec2::new(t.x, t.y).distance(Vec2::new(e.x, e.y));
                    assert!(d > 16.0, "{name}: {} is on the door {}", t.name, e.door);
                }
            }
        }
    }

    /// A game saved anywhere on any map (where you arrive through each door, the map's spawn, even standing on a door) loads
    /// back onto that map, on free ground, off every door, so it neither bounces through one nor sticks in a wall.
    #[test]
    fn a_game_saved_on_any_map_loads_back_there() {
        use crate::save::SaveData;
        for name in MAP_NAMES {
            let map = get(name);
            let nav = grid(map);
            let arrivals = MAP_NAMES
                .iter()
                .flat_map(|m| get(m).exits.iter())
                .filter(|e| e.to == *name)
                .filter_map(|e| e.arrive.map(Vec2::from_array));
            let doors = map.exits.iter().map(|e| Vec2::new(e.x, e.y));
            for feet in arrivals.chain(doors).chain([Vec2::from_array(map.spawn)]) {
                let mut data = SaveData::default();
                data.story.map = name.to_string();
                data.story.position = (feet - crate::player::FEET).to_array();
                let loaded = SaveData::from_json(&data.to_json()).expect("loads");
                assert_eq!(loaded.story.map, *name);
                let at = crate::player::restore_feet(loaded.story.position, &loaded.story.map, &nav);
                assert!(nav.walkable(nav.cell_at(at)), "{name}: saved at {feet}, loads into a wall at {at}");
                for e in &map.exits {
                    let d = Vec2::new(e.x, e.y).distance(at);
                    assert!(d > crate::interact::EXIT_RADIUS, "{name}: saved at {feet}, loads on the door {}", e.door);
                }
            }
        }
    }

    #[test]
    fn every_door_leads_to_open_ground() {
        for name in MAP_NAMES {
            let map = get(name);
            let nav = grid(map);
            assert!(
                nav.walkable(nav.cell_at(Vec2::from_array(map.spawn))),
                "{name}: spawn"
            );
            for exit in map.exits.iter().filter(|e| !e.to.is_empty()) {
                let to = get(&exit.to);
                let arrive = Vec2::from_array(exit.arrive.expect("arrive"));
                assert!(
                    grid(to).walkable(grid(to).cell_at(arrive)),
                    "{name} -> {}: arrives on a blocked cell",
                    exit.to
                );
                // and arriving doesn't put you straight back on the way out
                for back in to.exits.iter().filter(|e| e.door == exit.door) {
                    assert!(
                        arrive.distance(Vec2::new(back.x, back.y)) > crate::interact::EXIT_RADIUS + 4.0,
                        "{name} -> {}: arrives on the exit back",
                        exit.to
                    );
                }
            }
        }
    }

    #[test]
    fn everyone_and_everything_can_be_reached_from_the_spawn() {
        for name in MAP_NAMES {
            let map = get(name);
            let nav = grid(map);
            let start = nav.cell_at(Vec2::from_array(map.spawn));
            let spots = map
                .people
                .iter()
                .chain(&map.extras)
                .map(|p| (p.name.clone(), Vec2::new(p.x, p.y)))
                .chain(map.things.iter().map(|t| (t.name.clone(), Vec2::new(t.x, t.y))))
                .chain(map.exits.iter().map(|e| (e.door.clone(), Vec2::new(e.x, e.y))));
            for (what, at) in spots {
                let (goal, _) = nav.reach(nav.centre(start), at, crate::interact::REACH).unwrap();
                assert!(
                    nav.centre(goal).distance(at) <= crate::interact::REACH,
                    "{name}: {what} has no open ground within reach of the spawn"
                );
            }
        }
    }

    #[test]
    fn walking_along_the_street_stays_on_it() {
        let map = get("lane");
        let nav = grid(map);
        let road_y = map.height - 12.0 * TILE - 8.0; // the street's middle in game coordinates
        let mut at = Vec2::new(40.0, road_y);
        for p in nav.route(at, Vec2::new(560.0, road_y)) {
            assert!((p.y - road_y).abs() <= TILE, "the route leaves the street at {p}");
            at = p;
        }
        assert!(at.distance(Vec2::new(560.0, road_y)) < 1.0);
    }
}
