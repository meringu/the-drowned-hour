//! Lists every file the game can load (src/preload.rs loads them behind the title screen, so nothing pops in
//! later): image and sound paths quoted in the code and in the map files, each person's sprite in all eight
//! directions (they turn to face you), and everything in textures/ui.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const DIRECTIONS: [&str; 8] = ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"];

/// Quoted asset paths in `text`: "textures/...png", "maps/...png", "sound/...wav".
fn quoted(text: &str, out: &mut BTreeSet<String>) {
    for part in text.split('"') {
        let asset = (part.starts_with("textures/") || part.starts_with("maps/") || part.starts_with("sound/"))
            && (part.ends_with(".png") || part.ends_with(".wav"));
        if asset {
            out.insert(part.to_string());
        }
    }
}

fn files(dir: &Path, ext: &str, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            files(&p, ext, out);
        } else if p.extension().is_some_and(|x| x == ext) {
            out.push(p);
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=assets/maps");
    println!("cargo:rerun-if-changed=assets/textures/ui");
    let mut found = BTreeSet::new();
    let mut sources = vec![];
    files(Path::new("src"), "rs", &mut sources);
    files(Path::new("assets/maps"), "json", &mut sources);
    for f in &sources {
        quoted(&fs::read_to_string(f).unwrap(), &mut found);
    }
    let mut ui = vec![];
    files(Path::new("assets/textures/ui"), "png", &mut ui);
    for f in ui {
        found.insert(f.strip_prefix("assets").unwrap().to_string_lossy().trim_start_matches('/').to_string());
    }
    // people turn: every direction of a sprite named <base>_<direction>.png
    for p in found.clone() {
        if let Some((base, dir)) = p.trim_end_matches(".png").rsplit_once('_')
            && DIRECTIONS.contains(&dir)
        {
            for d in DIRECTIONS {
                found.insert(format!("{base}_{d}.png"));
            }
        }
    }
    let list: Vec<String> = found.into_iter().filter(|p| Path::new("assets").join(p).exists()).collect();
    let body = list.iter().map(|p| format!("    {p:?},\n")).collect::<String>();
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).join("preload.rs");
    fs::write(out, format!("pub const PRELOAD: &[&str] = &[\n{body}];\n")).unwrap();
}
