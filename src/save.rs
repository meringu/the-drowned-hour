//! The save, in the browser's local storage (a folder on desktop builds). The game saves on every change of map, after
//! every talk, and every few seconds while you walk.

use crate::player::Player;
use crate::story::Story;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Goes up when older saves can't be carried on from: they then start afresh.
const VERSION: u32 = 1;
const AUTOSAVE_SECONDS: f32 = 5.0;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SaveData {
    pub version: u32,
    #[serde(default)]
    pub story: Story,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            version: VERSION,
            story: Story::default(),
        }
    }
}

impl SaveData {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("save data serialises")
    }

    /// Reads a save, refusing one from another version of the game or that doesn't parse.
    pub fn from_json(text: &str) -> Option<Self> {
        let data: Self = serde_json::from_str(text).ok()?;
        if data.version != VERSION {
            return None;
        }
        Some(data)
    }
}

/// The game saved in a slot, if there is one that loads.
pub fn read(slot: usize) -> Option<SaveData> {
    storage::read(slot).and_then(|t| SaveData::from_json(&t))
}

/// Whether there's a game to continue: a save that has got anywhere.
pub fn has_save() -> bool {
    storage::read(0)
        .and_then(|t| SaveData::from_json(&t))
        .is_some_and(|d| d.story != Story::default())
}

/// The slot being played.
#[derive(Resource)]
pub struct Save {
    pub slot: usize,
    /// The save names a map this game doesn't have (it was made by a newer game, and an old copy of the page
    /// loaded): play on, but never write over it, so the newer game finds it as it was.
    pub keep: bool,
}

/// Ask for the game to be saved now.
#[derive(Message)]
pub struct SaveNow;

pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        // the game plays slot 0; the title screen continues it or starts over
        let slot = 0;
        let loaded = storage::read(slot)
            .and_then(|t| SaveData::from_json(&t))
            .unwrap_or_default();
        let keep = !crate::map::MAP_NAMES.contains(&loaded.story.map.as_str());
        app.insert_resource(Save { slot, keep })
            .insert_resource(loaded.story)
            .add_message::<SaveNow>()
            .add_systems(Update, (autosave.run_if(not(in_state(crate::Mode::Title))), write).chain());
    }
}

fn autosave(
    time: Res<Time>,
    mut since: Local<f32>,
    mut last: Local<Option<Vec2>>,
    player: Single<&Transform, With<Player>>,
    mut save: MessageWriter<SaveNow>,
) {
    *since += time.delta_secs();
    let pos = player.translation.truncate();
    if *since >= AUTOSAVE_SECONDS && last.is_none_or(|l| l.distance(pos) > 1.0) {
        *since = 0.0;
        *last = Some(pos);
        save.write(SaveNow);
    }
}

fn write(
    mut requests: MessageReader<SaveNow>,
    save: Res<Save>,
    mut story: ResMut<Story>,
    player: Single<&Transform, With<Player>>,
) {
    if requests.read().count() == 0 || save.keep {
        return;
    }
    story.position = player.translation.truncate().to_array();
    let data = SaveData {
        version: VERSION,
        story: story.clone(),
    };
    if let Err(e) = storage::write(save.slot, &data.to_json()) {
        warn!("could not save: {e}");
    }
}

#[cfg(not(test))]
fn key(slot: usize) -> String {
    format!("the-drowned-hour/slot{slot}")
}

#[cfg(target_arch = "wasm32")]
mod storage {
    fn local() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    pub fn read(slot: usize) -> Option<String> {
        local()?.get_item(&super::key(slot)).ok()?
    }

    pub fn write(slot: usize, text: &str) -> Result<(), String> {
        local()
            .ok_or("no local storage")?
            .set_item(&super::key(slot), text)
            .map_err(|e| format!("{e:?}"))
    }
}

/// In tests the slots are in memory, each test thread its own: playthroughs side by side don't share a save.
#[cfg(test)]
pub mod storage {
    use std::{cell::RefCell, collections::HashMap};

    thread_local!(static SLOTS: RefCell<HashMap<usize, String>> = RefCell::default());

    pub fn read(slot: usize) -> Option<String> {
        SLOTS.with_borrow(|s| s.get(&slot).cloned())
    }

    pub fn write(slot: usize, text: &str) -> Result<(), String> {
        SLOTS.with_borrow_mut(|s| s.insert(slot, text.to_string()));
        Ok(())
    }

    pub fn clear() {
        SLOTS.with_borrow_mut(HashMap::clear);
    }
}

#[cfg(all(not(target_arch = "wasm32"), not(test)))]
mod storage {
    use std::path::PathBuf;

    fn path(slot: usize) -> PathBuf {
        PathBuf::from("saves").join(format!("{}.json", super::key(slot).replace('/', "-")))
    }

    pub fn read(slot: usize) -> Option<String> {
        std::fs::read_to_string(path(slot)).ok()
    }

    pub fn write(slot: usize, text: &str) -> Result<(), String> {
        let path = path(slot);
        std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        std::fs::write(path, text).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut data = SaveData::default();
        data.story.position = [12.5, 300.0];
        data.story.flags.insert("along".into());
        data.story.facts.push("button".into());
        assert_eq!(SaveData::from_json(&data.to_json()), Some(data));
    }

    #[test]
    fn refuses_garbage_and_other_versions() {
        assert_eq!(SaveData::from_json("not json"), None);
        for version in [VERSION - 1, VERSION + 1] {
            let other = SaveData { version, ..default() };
            assert_eq!(SaveData::from_json(&other.to_json()), None);
        }
    }
}
