//! For the browser smoke test only (tools/smoke.cjs): with `#test` at the end of the address, the game writes what it is
//! doing to local storage ("the-drowned-hour/test") a few times a second, and takes one order at a time from
//! "the-drowned-hour/do": `talk:<person>`, `look:<thing>` or `door:<door>` on the map you are on, wherever you stand,
//! `end:<ending>`, and `book` for the notebook.

use crate::Mode;
use crate::map::CurrentMap;
use crate::player::{FEET, Player};
use crate::screen::GameCamera;
use crate::story::Story;
use bevy::prelude::*;

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        if enabled() {
            app.add_systems(Update, (write, act));
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn enabled() -> bool {
    web_sys::window().and_then(|w| w.location().hash().ok()).is_some_and(|h| h == "#test")
}

#[cfg(not(target_arch = "wasm32"))]
fn enabled() -> bool {
    false
}

#[allow(clippy::too_many_arguments)]
fn write(
    time: Res<Time>,
    mut since: Local<f32>,
    current: Res<CurrentMap>,
    mode: Res<State<Mode>>,
    story: Res<Story>,
    camera: Single<&Camera, With<GameCamera>>,
    talk: Res<crate::talk::Talk>,
) {
    *since += time.delta_secs();
    if *since < 0.2 {
        return;
    }
    *since = 0.0;
    let Some(rect) = camera.logical_viewport_rect() else {
        return;
    };
    let text = format!(
        r#"{{"map":"{}","mode":"{:?}","rect":[{},{},{},{}],"choice":{},"now":{},"flags":{:?}}}"#,
        current.name, mode.get(), rect.min.x, rect.min.y, rect.max.x, rect.max.y, talk.choosing(), story.now, story.flags.iter().collect::<Vec<_>>()
    );
    #[cfg(target_arch = "wasm32")]
    if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = s.set_item("the-drowned-hour/test", &text);
    }
    let _ = text;
}

/// Take an order from the smoke test ("talk:wren", "look:winch") and do it.
#[allow(clippy::too_many_arguments)]
fn act(
    mode: Res<State<Mode>>,
    story: Res<Story>,
    player: Single<&Transform, With<Player>>,
    people: Query<(&crate::map::Npc, &Children)>,
    mut bodies: Query<&mut Sprite, With<crate::map::Body>>,
    asset_server: Res<AssetServer>,
    mut talk: ResMut<crate::talk::StartTalk>,
    mut next: ResMut<NextState<Mode>>,
) {
    if *mode.get() != Mode::Explore {
        return;
    }
    let Some(order) = take_order() else {
        return;
    };
    let feet = player.translation.truncate() + FEET;
    match order.split_once(':') {
        Some(("talk", who)) => {
            // they turn to face you, as when you walk up to them
            for (npc, children) in &people {
                if npc.name == who
                    && let Some(turned) = crate::map::face_towards(npc, feet)
                {
                    for &c in children {
                        if let Ok(mut sprite) = bodies.get_mut(c) {
                            sprite.image = asset_server.load(turned.clone());
                        }
                    }
                }
            }
            talk.0.extend(story.talk(who));
        }
        Some(("look", what)) => talk.0.extend(story.look(what)),
        Some(("door", d)) => talk.0.extend(story.door(d)),
        _ if order == "book" => next.set(Mode::Notebook),
        Some(("end", id)) => {
            let id = crate::story::ENDINGS.iter().map(|e| e.0).find(|e| *e == id).expect("an ending");
            talk.0.push(crate::story::Step::End(id));
        }
        _ => warn!("unknown test order {order:?}"),
    }
}

#[cfg(target_arch = "wasm32")]
fn take_order() -> Option<String> {
    let s = web_sys::window()?.local_storage().ok()??;
    let order = s.get_item("the-drowned-hour/do").ok()??;
    let _ = s.remove_item("the-drowned-hour/do");
    Some(order)
}

#[cfg(not(target_arch = "wasm32"))]
fn take_order() -> Option<String> {
    None
}
