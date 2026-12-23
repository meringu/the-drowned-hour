//! The virtual screen: the short side of the window shows about 240 virtual pixels (15 rows of 16), scaled up by
//! the whole number that comes closest, and the long side shows as much of the world as fits. So pixels are the
//! same size whichever way a phone is held: sideways a Pixel 7 shows 566 x 236, upright 236 x 566. The only border
//! is the leftover of less than one scale step, in ink (docs/architecture.md, "The screen").

use crate::map;
use crate::player::Player;
use bevy::{
    camera::{ScalingMode, Viewport, visibility::RenderLayers},
    prelude::*,
    transform::TransformSystems,
};

/// What the short side aims for: much more and a phone's picture is too small.
pub const TARGET_SHORT: u32 = 240;
/// The palette's darkest colour, used for the border around the virtual screen.
pub const INK: Color = Color::srgb_u8(0x14, 0x10, 0x1a);

/// How the virtual screen sits in a window: `scale` physical pixels per virtual pixel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fit {
    pub scale: u32,
    pub width: u32,
    pub height: u32,
}

/// Fit the virtual screen into a window of `width` × `height` physical pixels.
pub fn fit(width: u32, height: u32) -> Fit {
    // the whole scale that brings the short side closest to the target (ties round down: a 1080 px side gets
    // x4 and 270 pixels, the size the art was drawn for)
    let short = width.min(height);
    let scale = ((short + TARGET_SHORT / 2 - 1) / TARGET_SHORT).max(1);
    Fit {
        scale,
        width: width / scale,
        height: height / scale,
    }
}

#[derive(Component)]
pub struct GameCamera;

/// Runs once the camera has been fitted to the window this frame.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FitCamera;

pub struct ScreenPlugin;

impl Plugin for ScreenPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(INK))
            .add_systems(Startup, setup)
            .add_systems(
                PostUpdate,
                (fit_camera, follow_player)
                    .chain()
                    .in_set(FitCamera)
                    .before(TransformSystems::Propagate),
            );
    }
}

fn setup(mut commands: Commands) {
    // paints the whole window ink, so the border around the viewport is never stale
    commands.spawn((
        Camera2d,
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(INK),
            ..default()
        },
        RenderLayers::layer(31),
    ));
    commands.spawn((
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(INK),
            ..default()
        },
        Projection::Orthographic(OrthographicProjection::default_2d()),
        Transform::default(),
        GameCamera,
        // the interface hangs off the camera, in front of the world
        children![(
            crate::ui::UiRoot,
            Transform::from_xyz(0.0, 0.0, 500.0),
            Visibility::default(),
        )],
    ));
}

fn fit_camera(
    window: Single<&Window>,
    camera: Single<(&mut Camera, &mut Projection), With<GameCamera>>,
) {
    let (width, height) = (window.physical_width(), window.physical_height());
    if width == 0 || height == 0 {
        return;
    }
    let f = fit(width, height);
    let size = UVec2::new(f.width * f.scale, f.height * f.scale);
    let viewport = Viewport {
        physical_position: (UVec2::new(width, height) - size) / 2,
        physical_size: size,
        ..default()
    };
    let (mut camera, mut projection) = camera.into_inner();
    if camera
        .viewport
        .as_ref()
        .map(|v| (v.physical_position, v.physical_size))
        != Some((viewport.physical_position, viewport.physical_size))
    {
        camera.viewport = Some(viewport);
    }
    if let Projection::Orthographic(ortho) = projection.as_mut() {
        let mode = ScalingMode::Fixed {
            width: f.width as f32,
            height: f.height as f32,
        };
        let same = matches!(ortho.scaling_mode, ScalingMode::Fixed { width, height }
            if width == f.width as f32 && height == f.height as f32);
        if !same {
            ortho.scaling_mode = mode;
        }
    }
}

/// Keep the player in the middle of the screen without showing past the map's edges.
fn follow_player(
    window: Single<&Window>,
    current: Res<map::CurrentMap>,
    camera: Single<(&mut Transform, &Projection), With<GameCamera>>,
    player: Single<&Transform, (With<Player>, Without<GameCamera>)>,
) {
    let (mut cam, projection) = camera.into_inner();
    let Projection::Orthographic(ortho) = projection else {
        return;
    };
    let ScalingMode::Fixed { width, height } = ortho.scaling_mode else {
        return;
    };
    let centre = |pos: f32, view: f32, size: f32| {
        if view >= size {
            size / 2.0
        } else {
            pos.clamp(view / 2.0, size - view / 2.0)
        }
    };
    // whole screen pixels: the ground stays crisp, and on a big screen (4 or 5 screen pixels to a virtual one) the
    // view glides rather than jumping a virtual pixel at a time
    let scale = fit(window.physical_width(), window.physical_height()).scale as f32;
    cam.translation.x = snap(centre(player.translation.x, width, current.size.x), scale);
    cam.translation.y = snap(centre(player.translation.y, height, current.size.y), scale);
}

/// `at` (virtual pixels) on the nearest whole screen pixel, `scale` screen pixels to a virtual one.
pub fn snap(at: f32, scale: f32) -> f32 {
    (at * scale).round() / scale
}

/// Where a point in the window (logical pixels, as touches and the cursor report) lands in the world.
pub fn window_to_world(camera: &Camera, transform: &GlobalTransform, point: Vec2) -> Option<Vec2> {
    let rect = camera.logical_viewport_rect()?;
    if !rect.contains(point) {
        return None;
    }
    camera
        .viewport_to_world_2d(transform, point - rect.min)
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The camera stays within half a screen pixel of where it should be, always on a whole screen pixel.
    #[test]
    fn the_camera_glides_by_screen_pixels() {
        for scale in [1.0, 3.0, 4.0, 5.0] {
            for i in 0..1000 {
                let x = 100.0 + i as f32 * 0.037;
                let at = snap(x, scale);
                assert!((at - x).abs() * scale <= 0.5 + 1e-3, "x{scale}: {at} for {x}");
                assert!((at * scale - (at * scale).round()).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn phones_held_sideways() {
        // Pixel 7: 863 x 360 CSS pixels at 2.625
        assert_eq!(fit(2265, 945), Fit { scale: 4, width: 566, height: 236 });
        // 20:9 phone
        assert_eq!(fit(2400, 1080), Fit { scale: 4, width: 600, height: 270 });
        // iPhone 15: 852 x 393 at 3
        assert_eq!(fit(2556, 1179), Fit { scale: 5, width: 511, height: 235 });
    }

    #[test]
    fn phones_held_upright_have_the_same_pixels() {
        assert_eq!(fit(945, 2265), Fit { scale: 4, width: 236, height: 566 });
        assert_eq!(fit(1179, 2556), Fit { scale: 5, width: 235, height: 511 });
    }

    #[test]
    fn desktop_windows_use_whole_scales() {
        assert_eq!(fit(2560, 1440), Fit { scale: 6, width: 426, height: 240 });
        assert_eq!(fit(1366, 768), Fit { scale: 3, width: 455, height: 256 });
    }

    #[test]
    fn tiny_windows_are_never_scaled_below_one() {
        assert_eq!(
            fit(320, 200),
            Fit {
                scale: 1,
                width: 320,
                height: 200
            }
        );
    }

    #[test]
    fn the_screen_fills_the_window_to_within_one_step() {
        for w in (400..4000).step_by(37) {
            for h in (400..4000).step_by(41) {
                let f = fit(w, h);
                let (dw, dh) = (w - f.width * f.scale, h - f.height * f.scale);
                assert!(dw < f.scale && dh < f.scale, "{w}x{h}: {f:?}");
                let short = f.width.min(f.height);
                assert!((200..=320).contains(&short), "{w}x{h}: {f:?}");
            }
        }
    }
}
