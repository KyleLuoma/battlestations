# Battlestations

An early Rust TUI for navigating local song cards, with optional online AI-assisted drafting. This is a first development slice, not performance-ready software: MIDI, audio control, a card editor, and mouse controls are not implemented.

## Run

With the WSL toolchain activated:

```sh
. "$HOME/.cargo/env"
cargo run -- examples/set.yaml
```

Provide a different set file path to open your own library. The default without an argument is `examples/set.yaml` relative to the current working directory. Existing song files are not rewritten.

| Key | Action |
|---|---|
| Up / Down or `k` / `j` | Previous / next song |
| Left / Right or `h` / `l` | Previous / next page |
| Page Up / Page Down | Scroll card by one line |
| Enter | Expand the song card / show the set list |
| `g` | Generate a song-card draft |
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

## AI-assisted song cards

Generation is optional; ordinary navigation remains offline. Configure an OpenAI-compatible chat-completions service in a private JSON or YAML file. For example, `.local/reflection.json` (the `.local/` directory is Git-ignored) must contain `base_url`, `api_key`, and the service's exact `model` identifier. The base URL is the API root, such as `https://provider.example/v1`; the app appends `/chat/completions`. Never commit credentials. HTTPS is required except for localhost testing, and redirects are not followed.

### Generation Workflow

1. Press `g` in the TUI to open the generation form.
2. Enter four fields (press Tab or ↑/↓ to navigate, Ctrl+L to browse files):
   - **Source file**: Path to a UTF-8 file containing song information (lyrics, chords, notes, etc.)
   - **Performance context**: Describe your instrument and role, e.g., `rhythm guitar, focus on chord changes and cues`
   - **New card filename**: A simple `.yaml` filename to save the generated card in the current set's directory
   - **Model config**: Path to your OpenAI-compatible service credentials (default: `.local/reflection.json`)

3. **Text editing**: While typing, use:
   - `←`/`→` or `Home`/`End` to move the cursor within a field
   - `Backspace` to delete before cursor, `Delete` to remove at cursor
   - `Ctrl+L` to open an inline file browser for the current field (↑/↓ to navigate, Enter to select, Backspace to go up)

4. When all fields are filled, press Enter on the last field (Model config) to send the request. **The entire source file and context are sent to the configured provider**, which may retain or process them under its own terms. Only send material you are authorized to share. Do not include secrets.

5. Wait for the model response (up to 90 seconds). The TUI remains responsive; press Escape to cancel.

6. Review the generated YAML:
   - Scroll with ↑/↓ or Page Up/Page Down
   - The model may infer song title and artist from the source material, or leave them "Unknown"
   - Long cards may be split across multiple pages
   - Check all facts, performance instructions, and rights before accepting

7. Press `s` to save and add the card to the set, or Escape to discard. Existing cards are never overwritten.

### Important Notes

- Saving rewrites the set YAML, so comments and formatting are lost; make a backup first if they matter.
- If the set changes during generation, saving is rejected.
- If saving the set fails after creating the card, the error reports its path; inspect that file and the set before retrying.
- Model errors are displayed without response bodies to avoid exposing credentials.
- Generated output must pass the existing song-card validation and contain exactly one arrangement.
- Large cards may be automatically split into multiple pages (up to ~40 content lines per page) to fit on typical terminal displays.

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
