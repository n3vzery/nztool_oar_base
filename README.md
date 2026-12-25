# nztool_oar_base

A stripped MIT base derived from [Nztool OAR](https://github.com/n3vzery/nztool_oar),
for building your own small desktop tool in Rust with egui.

It contains no Nztool features: no timer, no macros, no patcher, no
licensing, no updater, no Discord integration, no game logic. What you get
is the foundation only:

- A custom title bar with drag, minimize, maximize and close
- A sidebar icon dock with tabs
- Section cards, a toggle switch and labeled setting rows
- Color themes with presets, picked in the settings tab
- Settings that save to a JSON config file and load on start
- Placeholder example controls: checkbox, toggle, slider, text field, button

## Build

You need a stable Rust toolchain. On Windows:

```text
cargo build --release
```

The exe lands in `target/release/nztool_oar_base.exe`. It also builds and
runs on Linux with the same command.

For development:

```text
cargo run
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt
```

## Rename it

1. `APP_NAME` in `src/main.rs` - the title bar and window title.
2. `CONFIG_DIR_NAME` in `src/config.rs` - the config folder name.
3. `name` in `Cargo.toml` - the package and exe name.

## Project structure

```text
src/main.rs     Entry point, window size and options, APP_NAME
src/app.rs      Title bar, sidebar dock, tab pages, autosave
src/config.rs   Settings struct, JSON load and save, config path
src/theme.rs    Theme presets and the derived color palette
src/widgets.rs  Cards, toggle switch, labeled rows
src/icons.rs    Sidebar vector icons
```

## Add a tab

1. Add a variant to the `Tab` enum in `src/app.rs`.
2. Add an entry to the `tabs` list in `render_sidebar` with an icon from
   `src/icons.rs` (add your own icon variant there if needed).
3. Write a `render_<name>_tab` function and call it from the `match` in
   `update`.

## Add a feature

1. Add its settings as fields in `Config` in `src/config.rs`, with defaults.
   Old config files keep loading because missing fields fall back to the
   defaults.
2. Bind the fields to controls inside a `card(...)` on a tab. Changes save
   automatically.
3. Put the feature logic in its own module, for example `src/my_feature.rs`,
   and declare it in `src/main.rs`.

## Config location

- Windows: `%APPDATA%\your-tool\config.json`
- Linux: `$XDG_CONFIG_HOME/your-tool/config.json`, or
  `~/.config/your-tool/config.json`

The settings tab shows the exact path on your machine and can reset the
config to defaults.

## License

MIT. See [LICENSE](LICENSE). Use it for anything, including commercial
projects. Keep the copyright notice.
