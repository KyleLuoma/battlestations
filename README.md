# Battlestations

An early, offline Rust TUI for navigating local song cards. This is a first development slice, not performance-ready software: MIDI, audio control, a card editor, and mouse controls are not implemented.

## Run

With the WSL toolchain activated:

```sh
. "$HOME/.cargo/env"
cargo run -- examples/set.yaml
```

Provide a different set file path to open your own library. The default without an argument is `examples/set.yaml` relative to the current working directory. Errors are reported before the TUI starts; no song files are rewritten.

| Key | Action |
|---|---|
| Up / Down or `k` / `j` | Previous / next song |
| Left / Right or `h` / `l` | Previous / next page |
| Page Up / Page Down | Scroll card by one line |
| Enter | Expand the song card / show the set list |
| `q`, Escape, or Ctrl+C | Quit |

Song and page navigation stops at the ends. Changing songs returns to the first page; changing songs or pages resets scrolling. The expanded card retains the configured safe-area margins and remains navigable. Nothing is transmitted to instruments.

## Song cards and sets

Use the [example set](examples/set.yaml), [song card](examples/song-card.yaml), and [practice card](examples/practice-song.yaml) as starting points. YAML is read as UTF-8. Create your own content or use material you have permission to use.

- A set has `schema_version: 1`, a nonempty `id` and `title`, and a nonempty ordered `entries` list. Each entry has a `song` path (relative to the set file) and an `arrangement` ID. Entries can reuse the same song.
- Each song has `schema_version: 1`, a nonempty `id`, `title`, and `artist`, and at least one arrangement. Arrangement IDs are unique within a song; each arrangement has a nonempty `role` and at least one page. Page IDs are unique within an arrangement.
- A page contains `sections`; each section has a `type`, nonempty `title`, and a `content` list of strings. Supported types are `chord_chart`, `lyrics`, `melody`, `guitar_effects`, `synth_patch`, `sample`, and `cue`. Empty section lists and content lists are allowed.
- Optional set `view.insets` specifies `top`, `right`, `bottom`, and `left` terminal-cell margins. All default to zero. `view.ascii_borders: true` selects ASCII rather than Unicode borders. Optional `view.visible_sections` filters types in card order; an empty list hides all sections. On the Pi, the example uses the measured starting margins of 3 rows and 6 columns.
- Version 1 rejects unknown fields and unsupported versions. An optional arrangement `actions: []` is accepted for compatibility with the earlier draft, but **nonempty actions are rejected**: device controls have not been implemented. Never rely on patch notes as automatic MIDI commands.

Text that exceeds the card width wraps; Page Up/Down reveals overflow. The actual text size is controlled by the terminal/font, not the application. Smaller terminals may need smaller insets; if the safe area is too small, the interface displays a warning.

## Color themes

Themes are optional YAML files, loaded at startup. To try the [example theme](examples/theme.yaml), uncomment `theme: theme.yaml` under `view` in the example set. Theme paths are relative to the set file, just like song paths. Omit `view.theme` to keep the terminal's default colors. Restart after editing a theme.

Theme files require `schema_version: 1`. Under `ui`, each of `background`, `border`, `header`, `panel_title`, `set_item`, `selected`, `card_title`, `section_title`, `section_content`, `footer`, and `warning` accepts `foreground` and/or `background`. Under `sections`, use any supported section type, with `title` and/or `content` color styles; each supplied property overrides the corresponding general section color. Omitted properties inherit underlying styles: for example, selected items inherit `set_item`, and panel titles inherit the border. Otherwise, they inherit the safe-area background or terminal defaults. The selected song and section titles remain bold.

Colors may be `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `gray`, `dark_gray`, `light_red`, `light_green`, `light_yellow`, `light_blue`, `light_magenta`, `light_cyan`, or `white`, or a quoted hex color such as `"#80c0ff"`. Quote hex values because `#` starts a YAML comment. Color reproduction depends on the terminal; use named colors if the Pi console does not support RGB. Invalid colors, unknown fields, missing files, and unsupported theme versions are reported instead of ignored.

## Development

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The domain, file loading, session commands, and rendering are separate modules. Future MIDI/audio adapters may translate between external events and session commands or react to state changes without modifying the song-card or TUI modules. Adapter wiring and an explicit, validated device-action schema still need to be implemented; runtime plugin loading is not promised. See [architecture](docs/ARCHITECTURE.md) and [target setup](docs/DEVELOPMENT-ENVIRONMENT.md).
