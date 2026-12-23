use bevy::{prelude::*, transform::TransformSystems};

#[derive(Component, Default)]
pub struct ZSync(pub f32);

pub struct ZPlugin;

impl Plugin for ZPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, system.before(TransformSystems::Propagate));
    }
}

/// The z of something standing with its feet at `feet_y`, the same as a map object whose base is there (`ZSync` on
/// a child of a standing parent works out to this): lower on the screen is nearer, so drawn in front.
pub fn depth(feet_y: f32) -> f32 {
    10.0 - feet_y / 1000.0
}

fn system(mut query: Query<(&mut Transform, &GlobalTransform, &ZSync)>) {
    for (mut transform, global, z) in &mut query {
        transform.translation.z =
            (transform.translation.y - global.translation().y - z.0) / 1000.0 + 10.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wren stands on the map with no parent, and Wren's z still comes from Wren's feet like everything else: behind a tree when
    /// above its base, in front below.
    #[test]
    fn someone_lower_on_the_screen_is_drawn_in_front() {
        let tree_base = 200.0;
        assert!(depth(tree_base + 6.0) < depth(tree_base), "behind the tree");
        assert!(depth(tree_base - 6.0) > depth(tree_base), "in front of the tree");
    }
}
