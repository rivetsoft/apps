# Snapset

**Screenshot tests that don't need a screen.**

Headless screenshot tests for [egui](https://github.com/emilk/egui). Snapset draws a widget, a
screen or a whole `eframe` app in memory, with no display and no GPU, compares it with a
reference PNG, and tells you what changed.

Pre-release and private for now: the API will move, it isn't on crates.io yet, and it only speaks
egui 0.37.

```rust
use snapset::Scene;

#[test]
fn settings_page() {
    let mut scene = Scene::new([400.0, 300.0], |ui: &mut egui::Ui| {
        ui.heading("Settings");
        ui.checkbox(&mut true, "Show hidden files");
    });
    scene.settle();
    snapset::check!("settings", scene.picture());
}
```

The first run writes `tests/snapshots/settings.png`. Later runs compare against it. When a
picture differs, the test fails and leaves two files next to the reference:

- `settings.new.png`, what it looks like now
- `settings.diff.png`, the differing pixels in red over a faded copy of the reference

Run `SNAPSET_UPDATE=1 cargo test` to make the new pictures the references, then commit them. In CI
(`CI` set), a missing reference fails instead of being written.

## What's in it

- **A CPU renderer** (`snapset::soft`). egui's triangles, textures and premultiplied blending, as
  its GPU painters draw them, in plain Rust. No wgpu, no Vulkan driver in CI, and the same bytes on
  x86_64 and arm64, so the default tolerance is zero. CI checks one set of references on both.
- **A fixed clock.** Each frame moves exactly 1/60 s, so animations land on the same frame every
  run. `scene.frames_at(&[0.0, 0.1, 0.25])` draws the moments you pick, and `snapset::filmstrip`
  puts them side by side in one reference.
- **Input.** `click`, `right_click`, `drag`, `hover`, `key` and `type_text` queue events a frame
  at a time, and `settle` runs until egui stops asking for frames.
- **Whole apps.** With the `eframe` feature, `Scene::app(size, |cc| Box::new(MyApp::new(cc)))`
  runs an `eframe::App` as eframe would, minus the window.
- **A home of its own.** `Home::new()` points `HOME` and the XDG folders at a throwaway folder for
  the test, so an app reads the settings file you wrote there with `home.write(...)`, not yours.
  Everything is put back, and the folder removed, when it's dropped.
- **Fonts on the record.** A reference keeps a fingerprint of the font files that drew it. Draw
  with real fonts (`Fonts::egui().add(path, &[FontFamily::Proportional])`), and a picture drawn
  with another version of them fails as "drawn with other fonts", not as a wall of red. The
  `color-emoji` feature turns on epaint's color glyphs for emoji fonts.

## Next to egui_kittest

[egui_kittest](https://crates.io/crates/egui_kittest) is egui's own test harness, and it's great at
finding widgets by their accessibility labels and clicking them. Its snapshots are drawn through
wgpu, which in CI means a software Vulkan driver and thresholds for driver differences. Snapset
draws on the CPU, with no driver, and adds the fixtures an app needs (a home folder, pinned fonts,
animation frames). They can live in the same test suite.

## The example

[`examples/tally`](examples/tally) is a small eframe app that counts things and keeps them in
`$XDG_CONFIG_HOME/tally/tally.conf`. Its [tests](examples/tally/tests/screens.rs) draw it empty, with
sample counters in dark and light, after a click (as three animation frames) and after typing a
new counter.

```sh
cargo test --workspace --all-features   # check
SNAPSET_UPDATE=1 cargo test -p tally    # redraw Tally's references
cargo run -p tally                      # open it in a window
```

## Environment

| Variable | What it does |
| --- | --- |
| `SNAPSET_UPDATE=1` | Differing pictures become the references. |
| `SNAPSET_OUT=DIR` | Write `.new.png` and `.diff.png` files there instead of next to the references. |
| `SNAPSET_KEEP=1` | Keep each `Home` folder after the test, and print where. |
| `CI` | A missing reference fails instead of being written. |

## License

MIT OR Apache-2.0, at your option. Part of [Rivetsoft](https://rivetsoft.org).
