# Agents

Before you do anything in this repo, read [CONTRIBUTING.md](CONTRIBUTING.md) and follow it.

Then check whether the person you're working for has a commit in this repo's history:

```sh
for who in "$(git config user.email)" "$(git config user.name)" "$(gh api user -q .login 2>/dev/null)"; do
    [ -n "$who" ] && git log --author="$who" --oneline | head -1
done
```

Their commits may be under a different email, such as GitHub's noreply one, so this checks
their email, their name and their GitHub login. If it prints nothing, they're new, so:

- Don't open a pull request unless there's an issue for it that a maintainer has agreed to.
- Don't write issue or PR descriptions for them. They must write those themselves. You can
  tell them what to include.

If it prints a commit, they're an existing contributor, and those two rules don't apply.

## Working in the code

Sleeve is a [Rune](https://github.com/anomalyco/rune) app: a GPU-drawn Rust UI whose view is a
pure function of `App`. For Rune patterns (scenes, goldens, the clock, idle drawing), follow the
`rune-app` skill when you have it, and Rune's `crates/rune/README.md` at the rev `Cargo.toml`
pins. Find a Rune API in that source before you call it.

**Your real rekordbox library stays untouched.** Headless runs, tests and scenes build a
made-up demo library in a temporary folder. Never set `SLEEVE_LIBRARY=installed` or run the
`#[ignore]` probes unless the person asks, and then only against a copy.

### Commands

| What | Command |
|---|---|
| The gate (format, code shape, Rune pins, clippy, every test and golden) | `scripts/check` |
| Rewrite the goldens after a change you meant | `SLEEVE_UPDATE_GOLDENS=1 cargo test goldens`, then read `git diff goldens/` |
| List scenes | `cargo run -- --list-scenes` |
| Render a scene | `target/debug/sleeve --snap out.png --scene busy --at 1.5` (read the image) |
| A scene's element tree | `target/debug/sleeve --tree out.json --scene busy --at 1.5` |
| All scenes as a contact sheet | `python3 scripts/check.py` (a review aid, not the gate) |
| The app on demo data, in a window | `cargo run -- demo` |

Render at `--at 1.5`: Rune animates elements in, and earlier frames show them half in.

### Scenes and goldens

A scene is a named state in `src/scenes.rs`, listed in `SCENES` in `src/main.rs`. Add a scene for
each state you change (full, empty, failed, long text), then rewrite the goldens. A golden that
changes without a change you meant is a bug.

Time the view shows goes through `src/clock.rs` (`clock::since`, `clock::time_of_day`), which
headless renders and the goldens freeze. Read `Instant::elapsed` or the local time in a view only
through it.

### Environment variables

| Variable | Effect |
|---|---|
| `SLEEVE_LIBRARY=demo` | Opens the demo library (`installed` forces the real one) |
| `SLEEVE_NO_UPDATES=1` | No update checks |
| `SLEEVE_AUTOPLAY=1` | Plays the first analysed local track at launch, for timing the deck |
| `SLEEVE_BUILD` | Build number, baked in by the release workflow |
| `RB_LITE_FAKE_VOLUMES=a:b` | Folders that stand in for USB sticks |

### Where things live

Each module's `//!` doc says what it owns. `crates/rbl-*` keep their own style; `scripts/check`
formats and shape-checks `src/` only.

### What headless can't check

Headless renders cover layout, text and colour. These need a Mac with a window, and the person
to check them: audio play, pause and seek, Finder drops onto the window or a playlist, iCloud
downloads, USB eject and format, the updater and Restart, the traffic lights and window drag, IME
in Search, and anything driven by the wall clock while the window idles.
