//! Playing on a keyboard: the keys the game takes, and which of finger, mouse and keyboard the player used last. The
//! marks that only a keyboard needs (what the action key is for, the gold frame round what it would pick) show from the
//! first key to the next tap or click, and the prompts name what the player has in hand. A mouse that moves highlights
//! what it is over in the same way: a phone has no such thing as hovering.

use bevy::{ecs::system::SystemParam, input::InputSystems, prelude::*};

/// Talk, look, pick, go on.
const ACT: [KeyCode; 4] = [KeyCode::Space, KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::KeyE];
pub const LEFT: [KeyCode; 2] = [KeyCode::ArrowLeft, KeyCode::KeyA];
pub const RIGHT: [KeyCode; 2] = [KeyCode::ArrowRight, KeyCode::KeyD];
pub const UP: [KeyCode; 2] = [KeyCode::ArrowUp, KeyCode::KeyW];
pub const DOWN: [KeyCode; 2] = [KeyCode::ArrowDown, KeyCode::KeyS];
/// The notebook, wait, talk to Wren, skip, back.
const OTHERS: [KeyCode; 6] = [KeyCode::KeyN, KeyCode::KeyC, KeyCode::KeyT, KeyCode::KeyX, KeyCode::Tab, KeyCode::Escape];
const DIGITS: [KeyCode; 6] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6];
/// The action key does nothing this soon after something to pick comes up: it was hurrying along what came before.
pub const DEAF: f32 = 0.4;

/// What the player used last.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq)]
pub enum Using {
    #[default]
    Finger,
    Mouse,
    Keys,
}

impl Using {
    pub fn keys(self) -> bool {
        self == Using::Keys
    }
}

/// The keys that went down this frame.
#[derive(SystemParam)]
pub struct Keys<'w> {
    input: Res<'w, ButtonInput<KeyCode>>,
}

impl Keys<'_> {
    pub fn act(&self) -> bool {
        self.input.any_just_pressed(ACT)
    }

    pub fn just(&self, key: KeyCode) -> bool {
        self.input.just_pressed(key)
    }

    /// A step of the cursor: right and up are positive.
    pub fn step(&self) -> IVec2 {
        let axis = |neg, pos| self.input.any_just_pressed(pos) as i32 - self.input.any_just_pressed(neg) as i32;
        IVec2::new(axis(LEFT, RIGHT), axis(DOWN, UP))
    }

    /// The number key pressed, from 0 for 1.
    pub fn digit(&self) -> Option<usize> {
        DIGITS.iter().position(|d| self.input.just_pressed(*d))
    }

    /// Which way the held keys walk.
    pub fn walk(&self) -> Vec2 {
        let axis = |neg, pos| self.input.any_pressed(pos) as i32 - self.input.any_pressed(neg) as i32;
        IVec2::new(axis(LEFT, RIGHT), axis(DOWN, UP)).as_vec2().normalize_or_zero()
    }
}

pub struct KeysPlugin;

impl Plugin for KeysPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Using>().add_systems(PreUpdate, notice.after(InputSystems));
    }
}

fn notice(
    keys: Keys,
    mouse: Res<ButtonInput<MouseButton>>,
    mut moved: MessageReader<CursorMoved>,
    touches: Res<Touches>,
    mut using: ResMut<Using>,
) {
    // a nudge of the desk isn't picking up the mouse (on a phone a finger never moves it: that is a touch)
    let moved = moved.read().filter_map(|m| m.delta).map(Vec2::length).sum::<f32>() > 4.0;
    let now = if touches.iter_just_pressed().next().is_some() {
        Using::Finger
    } else if mouse.just_pressed(MouseButton::Left) || moved {
        Using::Mouse
    } else if keys.act() || keys.step() != IVec2::ZERO || keys.digit().is_some() || OTHERS.iter().any(|k| keys.just(*k)) {
        Using::Keys
    } else {
        return;
    };
    using.set_if_neq(now);
}
