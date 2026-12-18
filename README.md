# Project Red

A turn-based text RPG played in the terminal, written in Rust with [Ratatui](https://ratatui.rs).

Someone stole the Red Ember and the forge of Emberfall went cold. Create a hero, gear up in the village and follow the trail.

## Features

- Three classes (Human, Elf, Dwarf) with their own health and initiative.
- Turn-based fights with basic attacks, spells, mana, potions and experience levels.
- A merchant, a blacksmith who turns materials into armour, and a training fight.
- A five chapter story where your choices change later fights and the epilogue.
- Full screen interface with menus, health bars and animations.
- Automatic save in a compact, checksummed file.

## Run

Requires a recent stable [Rust toolchain](https://rustup.rs) with the 2024 edition.

```sh
git clone https://github.com/Ayfri/project-red-rust
cd project-red-rust
cargo run --release
```

## Controls

| Key                        | Action         |
| -------------------------- | -------------- |
| `↑` / `↓` or `k` / `j`     | Move           |
| `Enter`                    | Confirm        |
| `1` to `9`, `0` for tenth  | Pick an entry  |
| `Esc`                      | Go back        |
| `PageUp` / `PageDown`      | Scroll the log |
| `Ctrl` + `C`               | Quit           |

## Configuration

| Environment variable | Effect                                                                                          |
| -------------------- | ----------------------------------------------------------------------------------------------- |
| `PROJECT_RED_SAVE`   | Path of the save file, `project-red.sav` in the current folder by default.                      |
| `PROJECT_RED_PLAIN`  | Set it to play in plain line by line text. This mode is automatic when not run in a terminal. |

## Development

```sh
cargo test
cargo clippy --all-targets
cargo fmt
```

## License

[GPL-3.0](LICENSE)
