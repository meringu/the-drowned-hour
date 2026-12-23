//! Loads every image and sound the game can use while the title screen is up (the list is made by build.rs),
//! and keeps them loaded, so rooms and people never pop in a sprite late. It's small: every texture in the game
//! decodes to a few megabytes.

use bevy::asset::LoadState;
use bevy::prelude::*;

include!(concat!(env!("OUT_DIR"), "/preload.rs"));

/// Every preloaded file, held so it stays loaded.
#[derive(Resource, Default)]
pub struct Preload(Vec<UntypedHandle>);

impl Preload {
    /// How many files are in (loaded, or failed: a missing file must not hold the game up), of how many.
    pub fn progress(&self, assets: &AssetServer) -> (usize, usize) {
        let done = self
            .0
            .iter()
            .filter(|h| {
                assets.is_loaded_with_dependencies(h.id())
                    || matches!(assets.get_load_state(h.id()), Some(LoadState::Failed(_)))
            })
            .count();
        (done, self.0.len())
    }
}

pub struct PreloadPlugin;

impl Plugin for PreloadPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Preload>().add_systems(Startup, start);
    }
}

fn start(assets: Res<AssetServer>, mut preload: ResMut<Preload>) {
    // the playthrough test has no loaders for pictures and sound (src/live.rs), and nothing to wait for
    if cfg!(test) {
        return;
    }
    preload.0 = PRELOAD
        .iter()
        .map(|p| {
            if p.ends_with(".wav") {
                assets.load::<bevy_kira_audio::AudioSource>(*p).untyped()
            } else {
                assets.load::<Image>(*p).untyped()
            }
        })
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_has_what_the_first_screens_need() {
        for p in ["textures/ui/title.png", "textures/ui/logo.png", "textures/town/characters/inspector_south.png", "maps/square/ground.png",
            "textures/town/characters/wren_south.png", "textures/scenes/flood.png", "sound/rain.wav"]
        {
            assert!(PRELOAD.contains(&p), "{p} is not preloaded");
        }
        for p in PRELOAD {
            assert!(std::path::Path::new("assets").join(p).exists(), "{p}");
        }
    }
}
