//! The pixel font (tools/art/font.py): white glyphs on an atlas, one sprite per letter, tinted with a palette
//! colour. Text is laid out in whole virtual pixels so it stays crisp at every scale.

use bevy::{prelude::*, sprite::Anchor};
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Metrics {
    cell: [u32; 2],
    first: u32,
    columns: u32,
    line: u32,
    widths: Vec<u32>,
}

static METRICS: LazyLock<Metrics> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../assets/textures/ui/font.json")).expect("font.json")
});

/// Height of a line of text.
pub fn line() -> f32 {
    METRICS.line as f32
}

fn index(c: char) -> Option<usize> {
    let i = (c as u32).checked_sub(METRICS.first)? as usize;
    (i < METRICS.widths.len() && (METRICS.widths[i] > 0 || c == ' ')).then_some(i)
}

/// Whether the font can write a character.
#[cfg(test)]
pub fn has(c: char) -> bool {
    index(c).is_some()
}

fn glyph(c: char) -> usize {
    index(c).or_else(|| index('?')).unwrap_or(0)
}

/// How far a character moves the pen.
pub fn advance(c: char) -> f32 {
    METRICS.widths[glyph(c)] as f32 + 1.0
}

pub fn width(text: &str) -> f32 {
    let w: f32 = text.chars().map(advance).sum();
    (w - 1.0).max(0.0)
}

/// Break text into lines no wider than `max`, at spaces (and at newlines).
pub fn wrap(text: &str, max: f32) -> Vec<String> {
    let mut lines = vec![];
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            let candidate = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if width(&candidate) > max && !line.is_empty() {
                lines.push(std::mem::take(&mut line));
                line = word.to_string();
            } else {
                line = candidate;
            }
        }
        lines.push(line);
    }
    lines
}

#[derive(Resource, Clone)]
pub struct Font {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
}

pub struct FontPlugin;

impl Plugin for FontPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, setup);
    }
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let m = &*METRICS;
    let rows = (m.widths.len() as u32).div_ceil(m.columns);
    commands.insert_resource(Font {
        image: asset_server.load("textures/ui/font.png"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(m.cell[0], m.cell[1]),
            m.columns,
            rows,
            None,
            None,
        )),
    });
}

/// A glyph of some text, numbered in reading order so text can be typed out.
#[derive(Component)]
pub struct Glyph(pub usize);

impl Font {
    /// Spawn `text` under `parent`, the first line's top-left at `at` (the parent's space, y up), wrapped to
    /// `max` pixels. Returns the number of glyphs.
    pub fn spawn(
        &self,
        commands: &mut Commands,
        parent: Entity,
        text: &str,
        at: Vec2,
        color: Color,
        max: Option<f32>,
    ) -> usize {
        self.spawn_at_depth(commands, parent, text, at, color, max, 0.2)
    }

    /// `spawn` at depth `z` within the parent (a shadow goes behind its text).
    #[allow(clippy::too_many_arguments)]
    fn spawn_at_depth(
        &self,
        commands: &mut Commands,
        parent: Entity,
        text: &str,
        at: Vec2,
        color: Color,
        max: Option<f32>,
        z: f32,
    ) -> usize {
        let lines = match max {
            Some(m) => wrap(text, m),
            None => text.split('\n').map(str::to_string).collect(),
        };
        let mut n = 0;
        for (row, l) in lines.iter().enumerate() {
            let mut x = at.x.round();
            let y = (at.y - row as f32 * line()).round();
            for c in l.chars() {
                if c != ' ' {
                    commands.spawn((
                        Sprite {
                            color,
                            ..Sprite::from_atlas_image(
                                self.image.clone(),
                                TextureAtlas {
                                    layout: self.layout.clone(),
                                    index: glyph(c),
                                },
                            )
                        },
                        Anchor::TOP_LEFT,
                        Transform::from_xyz(x, y + 1.0, z),
                        Glyph(n),
                        ChildOf(parent),
                    ));
                    n += 1;
                }
                x += advance(c);
            }
        }
        n
    }

    /// Text with a 1 px ink shadow down and to the right, readable over the map.
    pub fn spawn_shadowed(
        &self,
        commands: &mut Commands,
        parent: Entity,
        text: &str,
        at: Vec2,
        color: Color,
    ) {
        // behind the text: at the same depth the two fight, and the shadow can cover the letters
        self.spawn_at_depth(commands, parent, text, at + Vec2::new(1.0, -1.0), crate::ui::INK, None, 0.1);
        self.spawn(commands, parent, text, at, color, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_the_story_uses_has_a_glyph() {
        for c in ('a'..='z').chain('A'..='Z').chain('0'..='9').chain(".,!?'\":;-+()/%&".chars()) {
            assert!(index(c).is_some(), "{c}");
        }
    }

    #[test]
    fn wrapping_keeps_lines_inside_the_width() {
        let text = "Ah! You must be the child. Of... someone. Boy or girl? Don't tell me, it'll come to me.";
        for l in wrap(text, 120.0) {
            assert!(width(&l) <= 120.0, "{l}");
        }
        assert_eq!(wrap("a\nb", 100.0), vec!["a", "b"]);
    }
}
