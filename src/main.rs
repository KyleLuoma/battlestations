mod ai;
mod config;
#[allow(dead_code)]
mod config_repository;
mod domain;
mod generation;
#[cfg(feature = "midi")]
mod midi;
mod midi_domain;
#[cfg(feature = "midi")]
mod midi_logger;
mod midi_service;
#[allow(dead_code)] // some helper APIs are only used by the rp360x_test bin
mod rp360x;
#[cfg(unix)]
mod runtime_control;
mod session;
mod settings;
mod theme;
mod ui;
mod view_manager;

use std::{
    env,
    fs::OpenOptions,
    io,
    io::Write,
    path::{Path, PathBuf},
    sync::Mutex,
};

use anyhow::{Context, Result, bail};
use crossterm::{
    cursor::Show,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use once_cell::sync::Lazy;
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::{
    generation::Generation,
    midi_service::MidiDeviceService,
    session::{Command, SelectedPatch, Session},
    settings::Settings,
};

fn default_set_path() -> PathBuf {
    "config/sets/set.yaml".into()
}

static DEBUG_LOG: Lazy<Mutex<Option<std::fs::File>>> = Lazy::new(|| Mutex::new(None));

fn init_debug_log() {
    let log_path = "/tmp/battlestations-debug.log";
    if let Ok(file) = OpenOptions::new().create(true).append(true).open(log_path) {
        *DEBUG_LOG.lock().unwrap() = Some(file);
    }
}

fn debug_log(msg: &str) {
    if let Ok(mut log) = DEBUG_LOG.lock() {
        if let Some(file) = log.as_mut() {
            let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
            let _ = writeln!(file, "[{}] {}", timestamp, msg);
        }
    }
}

fn main() -> Result<()> {
    init_debug_log();
    debug_log("[DEBUG] Battlestations starting...");

    // Initialize MIDI logger if feature enabled
    #[cfg(feature = "midi")]
    {
        debug_log("[DEBUG] MIDI feature is enabled");
        match midi_logger::init() {
            Ok(_) => debug_log("[OK] MIDI logger initialized"),
            Err(e) => debug_log(&format!(
                "[WARN] MIDI logger initialization failed (non-critical): {}",
                e
            )),
        }
    }

    #[cfg(not(feature = "midi"))]
    {
        debug_log("[WARNING] MIDI feature is NOT enabled!");
    }

    let mut args = env::args_os().skip(1);
    let path = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(default_set_path);
    if args.next().is_some() {
        bail!("usage: battlestations [set.yaml]");
    }
    let set = config::load_set(&path)?;

    // Load settings from default location
    let settings_path = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("battlestations/settings.yaml");
    let settings = Settings::load_or_default(&settings_path).unwrap_or_default();

    run(
        Session::new_with_settings(set, settings),
        path,
        settings_path,
    )
    .context("running the terminal interface")
}

/// Handle activating effects devices when song/arrangement changes.
/// Currently supports the DigiTech RP360XP ("rp360x"), which is controlled
/// over its CDC serial port rather than MIDI (see src/rp360x.rs).
/// `auto_effect` is the preset number as shown on the pedal display (1-based).
fn handle_effects_for_song(session: &mut Session, force: bool) {
    if !session.settings.midi.auto_program_change_on_load {
        return;
    }

    let effects: Vec<(String, u8)> = session
        .arrangement()
        .effects
        .iter()
        .map(|e| (e.device.clone(), e.auto_effect))
        .collect();

    // Skip if the same effects were already sent (e.g. page navigation
    // within the same arrangement), unless an explicit resend was requested.
    if !force && effects == session.active_effects {
        return;
    }

    for (device, preset) in &effects {
        match device.as_str() {
            "rp360x" => match rp360x::send_effect_to_rp360x(*preset, None) {
                Ok(()) => debug_log(&format!(
                    "[DEBUG] RP360XP: switched to pedal preset {preset}"
                )),
                Err(e) => debug_log(&format!("[ERROR] RP360XP: {e:#}")),
            },
            other => debug_log(&format!(
                "[WARN] Unknown effects device '{other}' (effect {preset} not sent)"
            )),
        }
    }

    session.active_effects = effects;
}

fn apply_patch<F>(
    session: &mut Session,
    device_service: &MidiDeviceService,
    device_id: &str,
    patch_id: &str,
    send: &mut F,
) -> Result<()>
where
    F: FnMut(
        &mut Session,
        &crate::midi_domain::MidiDevice,
        &crate::midi_domain::PatchInfo,
    ) -> Result<()>,
{
    let patch = device_service.find_patch(device_id, patch_id)?;
    let device = device_service
        .get_device(device_id)
        .ok_or_else(|| anyhow::anyhow!("device '{}' not found", device_id))?;
    if let Err(error) = send(session, device, patch) {
        session.active_patches.remove(device_id);
        return Err(error)
            .with_context(|| format!("sending patch ID '{}' to device '{}'", patch_id, device_id));
    }
    session.active_patches.insert(
        device_id.to_owned(),
        SelectedPatch {
            id: patch_id.to_owned(),
            info: patch.clone(),
        },
    );
    Ok(())
}

fn send_midi_patch(
    session: &mut Session,
    device: &crate::midi_domain::MidiDevice,
    patch: &crate::midi_domain::PatchInfo,
) -> Result<()> {
    #[cfg(feature = "midi")]
    {
        let _ = midi_logger::log_program_change(
            device.channel,
            patch.program,
            &patch.name,
            &device.name,
        );
        if let (Some(msb), Some(lsb)) = (patch.bank_msb, patch.bank_lsb) {
            session.midi_output.send_program_change_with_bank(
                device.channel,
                msb,
                lsb,
                patch.program,
            )
        } else {
            let message = midi::MidiOutputHelper::program_change(device.channel, patch.program);
            session.midi_output.send(&message)
        }
    }
    #[cfg(not(feature = "midi"))]
    {
        let _ = (session, device, patch);
        bail!("MIDI support is disabled")
    }
}

fn report_midi_error(session: &mut Session, error: &anyhow::Error) {
    let message = format!("{error:#}");
    debug_log(&format!("[ERROR] MIDI: {message}"));
    #[cfg(feature = "midi")]
    let _ = midi_logger::log_midi_event(&format!("SEND_FAILED: {message}"), None);
    match &mut session.midi_error {
        Some(existing) => {
            existing.push_str("; ");
            existing.push_str(&message);
        }
        None => session.midi_error = Some(message),
    }
}

fn handle_program_change_for_song_with<F>(
    session: &mut Session,
    device_service: &MidiDeviceService,
    mut send: F,
) where
    F: FnMut(
        &mut Session,
        &crate::midi_domain::MidiDevice,
        &crate::midi_domain::PatchInfo,
    ) -> Result<()>,
{
    if !session.settings.midi.auto_program_change_on_load {
        return;
    }

    let routing = session.arrangement().midi.clone();
    let previous_device = session.active_device.clone();
    session.active_device = routing.device.clone();
    session.active_device_name = routing
        .device
        .as_deref()
        .and_then(|id| device_service.get_device(id))
        .map(|device| device.name.clone());
    session.midi_error = None;

    if let (Some(device_id), Some(patch_id)) = (&routing.device, &routing.auto_patch) {
        let already_active = previous_device.as_deref() == Some(device_id)
            && session
                .active_patches
                .get(device_id)
                .is_some_and(|patch| patch.id == *patch_id);
        if !already_active {
            if let Err(error) = apply_patch(session, device_service, device_id, patch_id, &mut send)
            {
                report_midi_error(session, &error);
            }
        }
    }

    for mapping in &routing.instrument_patches {
        if let Err(error) = apply_patch(
            session,
            device_service,
            &mapping.device,
            &mapping.auto_patch,
            &mut send,
        ) {
            report_midi_error(
                session,
                &error.context(format!("instrument '{}'", mapping.instrument_id)),
            );
        }
    }
}

/// Handle sending program change when song/arrangement changes.
fn handle_program_change_for_song(session: &mut Session, device_service: &MidiDeviceService) {
    handle_program_change_for_song_with(session, device_service, send_midi_patch);
}

/// Open the patch selection menu for the currently active MIDI device
fn open_patch_selection(session: &mut Session, device_service: &MidiDeviceService) {
    let arrangement = session.arrangement();

    // Collect all MIDI devices from the arrangement
    let mut devices: Vec<(String, String)> = Vec::new();
    let mut device_patches: std::collections::HashMap<String, Vec<SelectedPatch>> =
        std::collections::HashMap::new();

    // Add legacy device (primary)
    if let Some(device_id) = &arrangement.midi.device {
        if let Some(device) = device_service.get_device(device_id) {
            let patches: Vec<SelectedPatch> = device
                .patches
                .iter()
                .map(|(id, info)| SelectedPatch {
                    id: id.clone(),
                    info: info.clone(),
                })
                .collect();
            devices.push((device_id.clone(), device.name.clone()));
            device_patches.insert(device_id.clone(), patches);
            debug_log(&format!(
                "[DEBUG] Added device: {} (id: {})",
                device.name, device_id
            ));
        }
    }

    // Add all per-instrument devices (avoid duplicates)
    for instrument_patch in &arrangement.midi.instrument_patches {
        let device_id = &instrument_patch.device;
        // Avoid duplicates
        if !devices.iter().any(|(id, _)| id == device_id) {
            if let Some(device) = device_service.get_device(device_id) {
                let patches: Vec<SelectedPatch> = device
                    .patches
                    .iter()
                    .map(|(id, info)| SelectedPatch {
                        id: id.clone(),
                        info: info.clone(),
                    })
                    .collect();
                devices.push((device_id.clone(), device.name.clone()));
                device_patches.insert(device_id.clone(), patches);
                debug_log(&format!(
                    "[DEBUG] Added device: {} (id: {})",
                    device.name, device_id
                ));
            }
        }
    }

    if devices.is_empty() {
        debug_log("[WARN] No MIDI devices configured for patch selection");
        return;
    }

    debug_log(&format!(
        "[DEBUG] Opening patch selection with {} devices",
        devices.len()
    ));
    session
        .patch_selection
        .open_for_devices(devices, device_patches);
}

fn apply_selected_patch(session: &mut Session, device_service: &MidiDeviceService) {
    if let Some(patch) = session.patch_selection.selected_patch() {
        let device_id = session.patch_selection.current_device_id();
        session.midi_error = None;
        if let Err(error) = apply_patch(
            session,
            device_service,
            &device_id,
            &patch.id,
            &mut send_midi_patch,
        ) {
            report_midi_error(session, &error);
        }
    }
}

fn load_device_service_for_set(set_path: &Path) -> Result<MidiDeviceService> {
    let midi_path = config::config_root_for_set(set_path).join("midi-devices.yaml");
    MidiDeviceService::from_file(&midi_path)
        .with_context(|| format!("loading MIDI devices from {}", midi_path.display()))
}

fn run(mut session: Session, set_path: PathBuf, settings_path: PathBuf) -> Result<()> {
    #[cfg(unix)]
    let runtime_control =
        match runtime_control::RuntimeControlListener::bind(runtime_control::default_socket_path())
        {
            Ok(control) => {
                debug_log("[OK] Runtime control socket ready");
                Some(control)
            }
            Err(error) => {
                debug_log(&format!("[WARN] Runtime control unavailable: {error:#}"));
                None
            }
        };
    enable_raw_mode().context("enabling raw terminal mode")?;
    if let Err(error) = execute!(io::stdout(), EnterAlternateScreen) {
        disable_raw_mode().context("restoring terminal after alternate-screen failure")?;
        return Err(error).context("entering alternate screen");
    }
    let result = (|| -> Result<()> {
        let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
        let mut generation: Option<Generation> = None;
        let mut redraw = true;

        // Initialize MIDI device service
        let mut device_service = match load_device_service_for_set(&set_path) {
            Ok(service) => service,
            Err(error) => {
                debug_log(&format!("[WARN] MIDI configuration unavailable: {error:#}"));
                MidiDeviceService::empty()
            }
        };

        // Attempt to initialize MIDI input (non-critical if it fails)
        #[cfg(feature = "midi")]
        let midi_handler = midi::MidiHandler::new().ok();
        #[cfg(feature = "midi")]
        let midi_config = midi::MidiConfig::default();
        #[cfg(not(feature = "midi"))]
        let _midi_handler: Option<()> = None;

        // Initialize MIDI output port (try to connect to mio device)
        #[cfg(feature = "midi")]
        {
            match session.midi_output.connect("mio") {
                Ok(()) => {
                    debug_log("[OK] MIDI output port connected: 'mio'");
                    debug_log("Ready to send program changes to synths");
                }
                Err(e) => {
                    debug_log(&format!("[ERROR] MIDI Connection Failed: {}", e));
                    debug_log("Available MIDI ports will be listed in debug log above");
                    debug_log("[WARN] Program changes will NOT be sent to devices");
                    debug_log("[WARN] Check ~/.battlestations/midi.log for available port names");
                }
            }
        }

        loop {
            #[cfg(unix)]
            if let Some(control) = &runtime_control {
                match control.accept() {
                    Ok(Some(stream)) => {
                        let response = match runtime_control::receive(&stream) {
                            Ok(runtime_control::ControlRequest::Status) => {
                                runtime_control::ControlResponse {
                                    ok: true,
                                    message: "TUI is running".into(),
                                    song: Some(session.song),
                                    page: Some(session.page),
                                }
                            }
                            Ok(runtime_control::ControlRequest::Reload {
                                set_path: expected_set,
                            }) => {
                                let expected_set = PathBuf::from(expected_set);
                                let active_set =
                                    set_path.canonicalize().unwrap_or_else(|_| set_path.clone());
                                let expected_set = expected_set
                                    .canonicalize()
                                    .unwrap_or_else(|_| expected_set.clone());
                                if active_set != expected_set {
                                    runtime_control::ControlResponse {
                                        ok: false,
                                        message: format!(
                                            "TUI is using {}; restart it with {}",
                                            active_set.display(),
                                            expected_set.display()
                                        ),
                                        song: Some(session.song),
                                        page: Some(session.page),
                                    }
                                } else {
                                    match (
                                        config::load_set(&set_path),
                                        load_device_service_for_set(&set_path),
                                    ) {
                                        (Ok(set), Ok(next_device_service)) => {
                                            let song_id = session
                                                .set
                                                .entries
                                                .get(session.song)
                                                .map(|entry| entry.song.id.clone());
                                            let arrangement_id = session.arrangement().id.clone();
                                            let page_id = session.page().id.clone();
                                            session.reload_set(
                                                set,
                                                song_id.as_deref(),
                                                &arrangement_id,
                                                &page_id,
                                            );
                                            device_service = next_device_service;
                                            handle_program_change_for_song(
                                                &mut session,
                                                &device_service,
                                            );
                                            handle_effects_for_song(&mut session, true);
                                            redraw = true;
                                            runtime_control::ControlResponse {
                                                ok: true,
                                                message: "configuration reloaded".into(),
                                                song: Some(session.song),
                                                page: Some(session.page),
                                            }
                                        }
                                        (Err(error), _) | (_, Err(error)) => {
                                            runtime_control::ControlResponse {
                                                ok: false,
                                                message: format!("{error:#}"),
                                                song: Some(session.song),
                                                page: Some(session.page),
                                            }
                                        }
                                    }
                                }
                            }
                            Err(error) => runtime_control::ControlResponse {
                                ok: false,
                                message: format!("{error:#}"),
                                song: Some(session.song),
                                page: Some(session.page),
                            },
                        };
                        if let Err(error) = runtime_control::respond(stream, &response) {
                            debug_log(&format!(
                                "[WARN] Runtime control response failed: {error:#}"
                            ));
                        }
                    }
                    Ok(None) => {}
                    Err(error) => {
                        debug_log(&format!("[WARN] Runtime control accept failed: {error:#}"))
                    }
                }
            }
            if let Some(generation) = &mut generation
                && generation.update()
            {
                redraw = true;
            }
            if redraw {
                terminal.draw(|frame| {
                    ui::draw(frame, &mut session);
                    if let Some(generation) = &generation {
                        generation.draw(frame, &session.set.view.insets);
                    }
                    if session.patch_selection.is_active {
                        ui::draw_patch_selection(frame, &session);
                    }
                })?;
                redraw = false;
            }

            // Check for MIDI input first (non-blocking)
            #[cfg(feature = "midi")]
            if let Some(midi) = &midi_handler {
                while let Some(msg) = midi.try_recv() {
                    if let Some(cmd) = msg.to_command(&midi_config) {
                        session.apply(cmd);
                        redraw = true;
                    }
                }
            }

            if !event::poll(std::time::Duration::from_millis(100))? {
                continue;
            }
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Release {
                    continue;
                }
                redraw = true;
                if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    break;
                }
                if let Some(active) = &mut generation {
                    if key.code == KeyCode::Esc && active.can_close() {
                        generation = None;
                    } else if let Some(set) = active.handle(key, &set_path) {
                        session.set = set;
                        session.song = session.set.entries.len() - 1;
                        session.page = 0;
                        generation = None;
                    }
                    continue;
                }

                // Handle patch selection input
                if session.patch_selection.is_active {
                    match key.code {
                        KeyCode::Esc => {
                            session.apply(Command::ClosePatchSelection);
                        }
                        // Device navigation - Left/Right arrows
                        KeyCode::Left => {
                            session.patch_selection.prev_device();
                            debug_log(&format!(
                                "[DEBUG] Switched to device: {}",
                                session.patch_selection.current_device_name()
                            ));
                        }
                        KeyCode::Right => {
                            session.patch_selection.next_device();
                            debug_log(&format!(
                                "[DEBUG] Switched to device: {}",
                                session.patch_selection.current_device_name()
                            ));
                        }
                        // Patch navigation - Up/Down arrows
                        KeyCode::Up if !session.patch_selection.use_numeric => {
                            if session.patch_selection.selected_index > 0 {
                                session.patch_selection.selected_index -= 1;
                            }
                        }
                        KeyCode::Down if !session.patch_selection.use_numeric => {
                            if session.patch_selection.selected_index + 1
                                < session.patch_selection.available_patches.len()
                            {
                                session.patch_selection.selected_index += 1;
                            }
                        }
                        // Numeric input mode
                        KeyCode::Char(c)
                            if session.patch_selection.use_numeric && c.is_ascii_digit() =>
                        {
                            session.patch_selection.numeric_input.push(c);
                            // Validate - keep only if <= 127
                            if let Ok(num) = session.patch_selection.numeric_input.parse::<u8>() {
                                if num > 127 {
                                    session.patch_selection.numeric_input.pop();
                                }
                            }
                        }
                        KeyCode::Backspace if session.patch_selection.use_numeric => {
                            session.patch_selection.numeric_input.pop();
                        }
                        // Quick select: 1-9 for first 9 patches
                        KeyCode::Char(c)
                            if !session.patch_selection.use_numeric && ('1'..='9').contains(&c) =>
                        {
                            let index = (c as usize) - ('1' as usize);
                            if index < session.patch_selection.available_patches.len() {
                                session.patch_selection.selected_index = index;
                                apply_selected_patch(&mut session, &device_service);
                                session.apply(Command::ClosePatchSelection);
                            }
                        }
                        // Apply selected patch
                        KeyCode::Enter => {
                            apply_selected_patch(&mut session, &device_service);
                            session.apply(Command::ClosePatchSelection);
                        }
                        _ => {}
                    }
                    continue;
                }

                let command = match key.code {
                    // Handle settings close first, before general exit
                    KeyCode::Esc if session.settings_open => Some(Command::CloseSettings),
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Char('g') => {
                        generation = Some(Generation::new());
                        None
                    }
                    KeyCode::Char('j') | KeyCode::Down => Some(Command::NextSong),
                    KeyCode::Char('k') | KeyCode::Up => Some(Command::PreviousSong),
                    KeyCode::Char('h') | KeyCode::Left => {
                        // Left/Right scroll within page content - section-aware
                        if session.card_expanded {
                            let size = terminal.size()?;
                            let safe_area = ui::safe_area(
                                ratatui::layout::Rect::new(0, 0, size.width, size.height),
                                &session.set.view.insets,
                            );
                            // Account for header (3) and footer (2), and borders
                            let content_height =
                                safe_area.height.saturating_sub(5).saturating_sub(2) as usize;
                            let content_width = safe_area.width.saturating_sub(2) as u16;
                            let lines = ui::content_lines(&session, content_width);
                            let new_offset = ui::prev_section_offset(
                                &lines,
                                session.display_page_offset as usize,
                                content_height,
                            );
                            session.display_page_offset = new_offset as u16;
                        }
                        None
                    }
                    KeyCode::Char('l') | KeyCode::Right => {
                        // Left/Right scroll within page content - section-aware
                        if session.card_expanded {
                            let size = terminal.size()?;
                            let safe_area = ui::safe_area(
                                ratatui::layout::Rect::new(0, 0, size.width, size.height),
                                &session.set.view.insets,
                            );
                            // Account for header (3) and footer (2), and borders
                            let content_height =
                                safe_area.height.saturating_sub(5).saturating_sub(2) as usize;
                            let content_width = safe_area.width.saturating_sub(2) as u16;
                            let lines = ui::content_lines(&session, content_width);
                            let new_offset = ui::next_section_offset(
                                &lines,
                                session.display_page_offset as usize,
                                content_height,
                            );
                            session.display_page_offset = new_offset as u16;
                        }
                        None
                    }
                    KeyCode::Char('s')
                        if !session.settings_open && !session.patch_selection.is_active =>
                    {
                        Some(Command::OpenSettings)
                    }
                    KeyCode::Char('m')
                        if !session.settings_open && !session.patch_selection.is_active =>
                    {
                        Some(Command::OpenPatchSelection)
                    }
                    KeyCode::Char('p')
                        if !session.settings_open && !session.patch_selection.is_active =>
                    {
                        Some(Command::ResendProgramChange)
                    }
                    KeyCode::Char(' ') if session.settings_open => {
                        // Toggle the auto program change setting
                        session.settings.midi.auto_program_change_on_load =
                            !session.settings.midi.auto_program_change_on_load;
                        let _ = session.settings.save(&settings_path);
                        None
                    }
                    KeyCode::Enter if key.kind == KeyEventKind::Press => Some(Command::ToggleCard),
                    KeyCode::PageUp => Some(Command::PreviousPage),
                    KeyCode::PageDown => Some(Command::NextPage),
                    KeyCode::Tab => {
                        if key.modifiers.contains(KeyModifiers::SHIFT) {
                            Some(Command::PreviousView)
                        } else {
                            Some(Command::NextView)
                        }
                    }
                    _ => None,
                };
                if let Some(command) = command {
                    session.apply(command);

                    // Handle program changes for song/arrangement navigation
                    if matches!(
                        command,
                        Command::NextSong
                            | Command::PreviousSong
                            | Command::NextPage
                            | Command::PreviousPage
                            | Command::ResendProgramChange
                    ) {
                        handle_program_change_for_song(&mut session, &device_service);
                        handle_effects_for_song(
                            &mut session,
                            matches!(command, Command::ResendProgramChange),
                        );
                    }

                    // Handle patch selection mode open
                    if matches!(command, Command::OpenPatchSelection) {
                        open_patch_selection(&mut session, &device_service);
                    }
                }
            } else {
                redraw = true;
            }
        }
        Ok(())
    })();
    let raw_result = disable_raw_mode();
    let screen_result = execute!(io::stdout(), LeaveAlternateScreen, Show);
    raw_result.context("disabling raw terminal mode")?;
    screen_result.context("leaving alternate screen")?;
    result
}

#[cfg(test)]
mod patch_routing_tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn defaults_to_live_config_set() {
        assert_eq!(default_set_path(), PathBuf::from("config/sets/set.yaml"));
    }

    fn example_session() -> Session {
        let set = config::load_set(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/set.yaml"
        )))
        .unwrap();
        let mut session = Session::new(set);
        session.song = 3;
        session.settings.midi.auto_program_change_on_load = true;
        session
    }

    fn service(path: &str) -> MidiDeviceService {
        MidiDeviceService::from_file(Path::new(env!("CARGO_MANIFEST_DIR")).join(path).as_path())
            .unwrap()
    }

    #[test]
    fn song_patch_ids_resolve_and_send_to_both_devices() {
        for device_file in ["config/midi-devices.yaml", "examples/midi-devices.yaml"] {
            let service = service(device_file);
            let mut session = example_session();
            let mut sent = Vec::new();
            handle_program_change_for_song_with(&mut session, &service, |_, device, patch| {
                sent.push((
                    device.id.clone(),
                    patch.name.clone(),
                    patch.bank_msb,
                    patch.bank_lsb,
                    patch.program,
                ));
                Ok(())
            });
            assert!(
                session.midi_error.is_none(),
                "{device_file}: {:?}",
                session.midi_error
            );
            assert!(sent.contains(&(
                "roland-rd700".into(),
                "Strings".into(),
                Some(87),
                Some(68),
                9
            )));
            assert!(
                sent.iter()
                    .any(|(id, name, _, _, program)| id == "korg-microkorg"
                        && name == "Pad"
                        && *program == 32)
            );
            assert_eq!(session.active_patches["roland-rd700"].id, "strings");
            assert_eq!(session.active_patches["korg-microkorg"].id, "Pad");
        }
    }

    #[test]
    fn config_song_references_match_config_device_ids() {
        let song: domain::Song = serde_yaml_ng::from_str(
            &std::fs::read_to_string(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/config/songs/when-you-were-young-multi.yaml"
            ))
            .unwrap(),
        )
        .unwrap();
        let routing = &song.arrangements[0].midi;
        let service = service("config/midi-devices.yaml");
        service
            .find_patch(
                routing.device.as_deref().unwrap(),
                routing.auto_patch.as_deref().unwrap(),
            )
            .unwrap();
        for mapping in &routing.instrument_patches {
            service
                .find_patch(&mapping.device, &mapping.auto_patch)
                .unwrap();
        }
    }

    #[test]
    fn manual_selection_retains_patch_id_and_tracks_per_device() {
        let service = service("config/midi-devices.yaml");
        let mut session = example_session();
        open_patch_selection(&mut session, &service);
        let index = session
            .patch_selection
            .available_patches
            .iter()
            .position(|patch| patch.id == "strings")
            .unwrap();
        session.patch_selection.selected_index = index;
        let selected = session.patch_selection.selected_patch().unwrap();
        assert_eq!(selected.info.name, "Strings");

        apply_patch(
            &mut session,
            &service,
            "roland-rd700",
            &selected.id,
            &mut |_, _, _| Ok(()),
        )
        .unwrap();
        apply_patch(
            &mut session,
            &service,
            "korg-microkorg",
            "Pad",
            &mut |_, _, _| Ok(()),
        )
        .unwrap();
        assert_eq!(session.active_patches["roland-rd700"].id, "strings");
        assert_eq!(session.active_patches["korg-microkorg"].id, "Pad");
    }

    #[test]
    fn missing_patch_id_is_reported_without_blocking_other_devices() {
        let service = service("config/midi-devices.yaml");
        let mut session = example_session();
        let arrangement = &mut session.set.entries[3].song.arrangements[0];
        arrangement.midi.auto_patch = Some("Strings".into());
        arrangement.midi.instrument_patches[1].auto_patch = "Strings".into();
        let mut sent = Vec::new();
        handle_program_change_for_song_with(&mut session, &service, |_, device, _| {
            sent.push(device.id.clone());
            Ok(())
        });
        assert_eq!(sent, vec!["korg-microkorg"]);
        assert!(
            session
                .midi_error
                .as_deref()
                .unwrap()
                .contains("patch ID 'Strings' not found on device 'roland-rd700'")
        );
        assert!(!session.active_patches.contains_key("roland-rd700"));
    }

    #[test]
    fn failed_send_is_not_recorded_and_legacy_patch_is_retried() {
        let service = service("config/midi-devices.yaml");
        let mut session = example_session();
        session.set.entries[3].song.arrangements[0]
            .midi
            .instrument_patches
            .clear();
        let mut attempts = 0;
        handle_program_change_for_song_with(&mut session, &service, |_, _, _| {
            attempts += 1;
            bail!("output disconnected")
        });
        assert!(
            session
                .midi_error
                .as_deref()
                .unwrap()
                .contains("output disconnected")
        );
        assert!(!session.active_patches.contains_key("roland-rd700"));
        handle_program_change_for_song_with(&mut session, &service, |_, _, _| {
            attempts += 1;
            Ok(())
        });
        assert_eq!(attempts, 2);
        assert!(session.midi_error.is_none());
        assert_eq!(session.active_patches["roland-rd700"].id, "strings");
    }
}
