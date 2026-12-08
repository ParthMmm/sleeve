//! Golden trees: every demo scene, built in the test process as `--scene` builds it, run for
//! 1.5 s of frames, settled, and written as one line per element in `goldens/<scene>.txt`.
//! A change to what any scene shows fails `cargo test`; rewrite the files with
//! `SLEEVE_UPDATE_GOLDENS=1 cargo test goldens` and read `git diff goldens/`.
//!
//! Every scene reads one made-up demo library in a temporary folder, never a real one. Layout
//! and text run on the CPU with the theme's fonts only (no system fonts), and the clock is frozen
//! ([`crate::clock`]), so the trees match on every run, with no GPU. Covers and waveform pixels
//! are not in the tree; `--snap` renders show those.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rune::{Env, Runtime};

use crate::app::App;
use crate::library::Source;
use rbl_db::LibraryLocation;

const SIZE: (f32, f32) = (1280.0, 800.0);

/// The checkout this run tests, read at run time: a test binary built in one worktree and run
/// from another writes only where it was run.
fn checkout() -> PathBuf {
    std::env::var_os("CARGO_MANIFEST_DIR").map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")), PathBuf::from)
}

/// The temporary folder that holds the demo library, removed when the test ends, even by a panic.
struct DemoDir(PathBuf);

impl Drop for DemoDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The demo app with its library read, as a headless run starts it.
fn demo_app(dir: &Path, location: &LibraryLocation) -> App {
    let mut s = App::new();
    s.source = Source::Fixture(dir.to_owned());
    s.land(crate::library::reload(location.clone(), 1));
    s.sticks = Vec::new();
    s
}

/// The scene's elements, settled, one line each.
fn tree(dir: &Path, location: &LibraryLocation, apply: fn(&mut App)) -> String {
    let mut s = demo_app(dir, location);
    apply(&mut s);
    let text = rune::text::TextSystem::new(rune_theme_opencode::FONTS, rune_theme_opencode::FAMILIES);
    let mut rt = Runtime::with_text(s, crate::ui::view, SIZE, Env::new(true, 1.0), text);
    rt.poll = Some(|s: &mut App, clock, tx| s.poll(clock, tx));
    rt.frame(0.0);
    // The deck's grid is read on a worker; wait for it so every run shows it.
    let deadline = Instant::now() + Duration::from_secs(30);
    while rt.state.deck_grid_rx.is_some() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
        rt.frame(0.0);
    }
    assert!(rt.state.deck_grid_rx.is_none(), "the deck's grid never landed in 30 s");
    for _ in 0..3 {
        rt.frame(0.5);
    }
    rt.settle_all();
    rt.frame(0.0);
    let demo = dir.to_string_lossy().into_owned();
    let mut out = String::new();
    for e in rt.elements().iter().filter(|e| !e.exiting) {
        let depth = e.path.matches('/').count();
        let name = e.path.rsplit('/').next().unwrap_or_default();
        let field = |v: &Option<String>| v.as_deref().map_or_else(|| "-".to_owned(), |t| t.replace('\n', "\\n").replace(&demo, "<demo>"));
        let [x, y, w, h] = e.rect.map(|v| (v * 10.0).round() / 10.0);
        let color = e.text_color.map_or_else(|| "-".to_owned(), |c| c.hex());
        let _ = writeln!(out, "{:depth$}{name}\t{}\t{}\t{}\t{}\t{x},{y},{w},{h}\t{}\t{color}\t{:.2}", "", e.role, field(&e.key), field(&e.label), field(&e.text), e.fill.hex(), e.opacity);
    }
    out
}

#[test]
fn every_scene_draws_as_its_golden() {
    crate::clock::freeze_here();
    let update = std::env::var_os("SLEEVE_UPDATE_GOLDENS").is_some_and(|v| !v.is_empty() && v != "0");
    let (folder, actual) = (checkout().join("goldens"), checkout().join("target/goldens-actual"));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::create_dir_all(&actual).unwrap();
    // Building the demo library analyses three tracks, which takes seconds, so every scene reads
    // this one. Scenes change only what the app holds in memory, never the library.
    let demo = DemoDir(std::env::temp_dir().join(format!("sleeve-goldens-{}", std::process::id())));
    let _ = std::fs::remove_dir_all(&demo.0);
    let location = crate::library::load(&Source::Fixture(demo.0.clone())).unwrap_or_else(|e| panic!("the demo library didn't build: {e}")).location;
    let mut differ = Vec::new();
    for (name, apply) in crate::SCENES {
        let got = tree(&demo.0, &location, *apply);
        let path = folder.join(format!("{name}.txt"));
        if update {
            std::fs::write(&path, &got).unwrap();
        } else if std::fs::read_to_string(&path).unwrap_or_default() != got {
            std::fs::write(actual.join(format!("{name}.txt")), &got).unwrap();
            differ.push(*name);
        }
    }
    // A golden whose scene is gone from SCENES checks nothing.
    let mut orphans = Vec::new();
    for entry in std::fs::read_dir(&folder).unwrap() {
        let path = entry.unwrap().path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".txt")) else { continue };
        if !crate::SCENES.iter().any(|(scene, _)| *scene == name) {
            if update {
                std::fs::remove_file(&path).unwrap();
            } else {
                orphans.push(name.to_owned());
            }
        }
    }
    assert!(orphans.is_empty(), "goldens/ holds files for scenes not in SCENES: {orphans:?}. Delete them, or rewrite with SLEEVE_UPDATE_GOLDENS=1 cargo test goldens.");
    assert!(
        differ.is_empty(),
        "scenes differ from goldens/: {differ:?} (now in target/goldens-actual/; `diff -r goldens target/goldens-actual` shows how). If meant, rewrite with SLEEVE_UPDATE_GOLDENS=1 cargo test goldens and read the diff."
    );
}
