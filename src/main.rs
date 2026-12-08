mod ai;
mod config;
mod domain;
mod generation;
#[cfg(feature = "midi")]
mod midi;
#[cfg(feature = "midi")]
mod midi_logger;
mod midi_domain;
mod midi_service;
mod session;
mod settings;
mod theme;
mod ui;
mod view_manager;

use std::{env, io, path::PathBuf, fs::OpenOptions, io::Write, sync::Mutex};

use anyhow::{Context, Result, bail};
use crossterm::{
    cursor::Show,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use once_cell::sync::Lazy;

use crate::{
    generation::Generation,
    midi_service::MidiDeviceService,
    session::{Command, Session},
    settings::Settings,
};

static DEBUG_LOG: Lazy<Mutex<Option<std::fs::File>>> = Lazy::new(|| Mutex::new(None));

fn init_debug_log() {
    let log_path = "/tmp/battlestations-debug.log";
    if let Ok(file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
    {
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
            Ok(_) => debug_log("✓ MIDI logger initialized"),
            Err(e) => debug_log(&format!("⚠ MIDI logger initialization failed (non-critical): {}", e)),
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
        .unwrap_or_else(|| "examples/set.yaml".into());
    if args.next().is_some() {
        bail!("usage: battlestations [set.yaml]");
    }
    let set = config::load_set(&path)?;
    
    // Load settings from default location
    let settings_path = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("battlestations/settings.yaml");
    let settings = Settings::load_or_default(&settings_path).unwrap_or_default();
    
    run(Session::new_with_settings(set, settings), path, settings_path)
        .context("running the terminal interface")
}

/// Handle sending program change when song/arrangement changes
fn handle_program_change_for_song(session: &mut Session, device_service: &MidiDeviceService) {
    debug_log("[DEBUG] handle_program_change_for_song called");
    debug_log(&format!("[DEBUG]   auto_program_change_on_load: {}", session.settings.midi.auto_program_change_on_load));
    
    if !session.settings.midi.auto_program_change_on_load {
        debug_log("[DEBUG]   Returning: auto_program_change_on_load is disabled");
        return;
    }

    let arrangement = session.arrangement();
    debug_log(&format!("[DEBUG]   Current arrangement: id={}", arrangement.id));
    debug_log(&format!("[DEBUG]   Arrangement MIDI device: {:?}", arrangement.midi.device));
    debug_log(&format!("[DEBUG]   Arrangement MIDI auto_patch: {:?}", arrangement.midi.auto_patch));
    debug_log(&format!("[DEBUG]   Active device: {:?}", session.active_device));
    debug_log(&format!("[DEBUG]   Active patch: {:?}", session.active_patch));
    
    // Check if device or patch changed (legacy single-device mode)
    if !session.has_device_changed() && session.active_patch == arrangement.midi.auto_patch {
        // But still need to check if we have per-instrument patches to load
        if arrangement.midi.instrument_patches.is_empty() {
            debug_log("[DEBUG]   Returning: Nothing changed and no instrument patches");
            return;
        }
    }

    debug_log("[DEBUG]   Proceeding with program change...");

    // Legacy single-device program change (device + auto_patch)
    if let Some(ref device_id) = arrangement.midi.device {
        debug_log(&format!("[DEBUG]   Looking up device: {}", device_id));
        if let Some(device) = device_service.get_device(device_id) {
            debug_log(&format!("[DEBUG]   Found device: {} on channel {}", device.name, device.channel));
            // Look up patch
            if let Some(ref patch_name) = arrangement.midi.auto_patch {
                debug_log(&format!("[DEBUG]   Looking up patch: {}", patch_name));
                if let Some(patch) = device_service.get_patch(device_id, patch_name) {
                    debug_log(&format!("[DEBUG]   Found patch: {} (program {})", patch.name, patch.program));
                    // Generate and send program change
                    #[cfg(feature = "midi")]
                    {
                        let pc_msg = midi::MidiOutputHelper::program_change(device.channel, patch.program);
                        debug_log("[DEBUG]   Logging program change...");
                        let _ = midi_logger::log_program_change(device.channel, patch.program, patch_name, &device.name);
                        debug_log(&format!("[DEBUG]   Sending MIDI message: {:?}", pc_msg));
                        if let Err(e) = session.midi_output.send(&pc_msg) {
                            debug_log(&format!("Error sending program change to {}: {}", device.name, e));
                            let _ = midi_logger::log_midi_event(&format!("SEND_FAILED: {} - {}", device.name, e), None);
                        } else {
                            debug_log(&format!("Program Change: {} on {}, channel {} -> program {}", 
                                     patch_name, device.name, device.channel, patch.program));
                        }
                    }
                    #[cfg(not(feature = "midi"))]
                    {
                        debug_log(&format!("Program Change (MIDI disabled): {} on {}", patch_name, device.name));
                    }
                } else {
                    debug_log(&format!("[DEBUG]   Patch '{}' not found on device '{}'", patch_name, device_id));
                }
            } else {
                debug_log("[DEBUG]   No auto_patch defined");
            }
        } else {
            debug_log(&format!("[DEBUG]   Device '{}' not found", device_id));
        }
    } else {
        debug_log("[DEBUG]   No MIDI device configured for this arrangement");
    }

    // Per-instrument MIDI configuration (new multi-device mode)
    for instrument_patch in &arrangement.midi.instrument_patches {
        debug_log(&format!("[DEBUG]   Looking up device: {} for instrument: {}", instrument_patch.device, instrument_patch.instrument_id));
        if let Some(device) = device_service.get_device(&instrument_patch.device) {
            debug_log(&format!("[DEBUG]   Device found: {} on channel {}", device.name, device.channel));
            debug_log(&format!("[DEBUG]   Looking up patch: {}", instrument_patch.auto_patch));
            if let Some(patch) = device_service.get_patch(&instrument_patch.device, &instrument_patch.auto_patch) {
                debug_log(&format!("[DEBUG]   Patch found: {} (program {})", patch.name, patch.program));
                // Generate and send program change
                #[cfg(feature = "midi")]
                {
                    let pc_msg = midi::MidiOutputHelper::program_change(device.channel, patch.program);
                    let _ = midi_logger::log_program_change(device.channel, patch.program, &instrument_patch.auto_patch, &device.name);
                    if let Err(e) = session.midi_output.send(&pc_msg) {
                        debug_log(&format!("Error sending program change to {} ({}): {}", device.name, instrument_patch.instrument_id, e));
                        let _ = midi_logger::log_midi_event(&format!("SEND_FAILED: {} ({}) - {}", device.name, instrument_patch.instrument_id, e), None);
                    } else {
                        debug_log(&format!("Program Change ({}): {} on {}, channel {} -> program {}", 
                                 instrument_patch.instrument_id, 
                                 instrument_patch.auto_patch, 
                                 device.name, 
                                 device.channel,
                                 patch.program));
                    }
                }
                #[cfg(not(feature = "midi"))]
                {
                    debug_log(&format!("Program Change (MIDI disabled, {}): {} on {}", 
                             instrument_patch.instrument_id,
                             instrument_patch.auto_patch, 
                             device.name));
                }
            } else {
                debug_log(&format!("[DEBUG]   Patch '{}' not found on device {}", instrument_patch.auto_patch, instrument_patch.device));
            }
        } else {
            debug_log(&format!("[DEBUG]   Device '{}' not found", instrument_patch.device));
        }
    }

    // Update active tracking
    session.update_active_device();
}

/// Open the patch selection menu for the currently active MIDI device
fn open_patch_selection(session: &mut Session, device_service: &MidiDeviceService) {
    // Get the currently active device (from arrangement or active_device)
    let device_id = session.active_device.clone().or_else(|| {
        session.arrangement().midi.device.clone()
    });

    if let Some(device_id) = device_id {
        if let Some(device) = device_service.get_device(&device_id) {
            debug_log(&format!("[DEBUG] Opening patch selection for device: {} (id: {})", device.name, device_id));
            
            // Get available patches for this device
            let patches: Vec<(String, u8)> = device.patches
                .values()
                .map(|p| (p.name.clone(), p.program))
                .collect::<Vec<_>>()
                .into_iter()
                // Sort by program number for display
                .collect();

            // Store the device ID, not the name, so we can look it up later
            session.patch_selection.open_for_device(device_id, patches);
        } else {
            debug_log("[WARN] Device not found for patch selection");
        }
    } else {
        debug_log("[WARN] No active device set for patch selection");
    }
}

fn run(mut session: Session, set_path: PathBuf, settings_path: PathBuf) -> Result<()> {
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
        let device_service = MidiDeviceService::new();
        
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
                    debug_log("✅ MIDI output port connected: 'mio'");
                    debug_log("Ready to send program changes to synths");
                }
                Err(e) => {
                    debug_log(&format!("❌ MIDI Connection Failed: {}", e));
                    debug_log("Available MIDI ports will be listed in debug log above");
                    debug_log("⚠️ Program changes will NOT be sent to devices");
                    debug_log("⚠️ Check ~/.battlestations/midi.log for available port names");
                }
            }
        }

        loop {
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
                        KeyCode::Up if !session.patch_selection.use_numeric => {
                            if session.patch_selection.selected_index > 0 {
                                session.patch_selection.selected_index -= 1;
                            }
                        }
                        KeyCode::Down if !session.patch_selection.use_numeric => {
                            if session.patch_selection.selected_index + 1 < session.patch_selection.available_patches.len() {
                                session.patch_selection.selected_index += 1;
                            }
                        }
                        KeyCode::Char(c) if session.patch_selection.use_numeric && c.is_ascii_digit() => {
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
                        KeyCode::Char(c) if !session.patch_selection.use_numeric && ('1'..='9').contains(&c) => {
                            // Quick select: 1-9 for first 9 patches
                            let index = (c as usize) - ('1' as usize);
                            if index < session.patch_selection.available_patches.len() {
                                if let Some(pc) = session.patch_selection.selected_patch() {
                                    session.patch_selection.selected_index = index;
                                    // Send and close
                                    if let Some(pc) = session.patch_selection.selected_patch() {
                                        #[cfg(feature = "midi")]
                                        {
                                            debug_log(&format!("[DEBUG] Sending program change: {} via {}", pc, session.patch_selection.current_device));
                                            // Look up device to get channel
                                            if let Some(device) = device_service.get_device(&session.patch_selection.current_device) {
                                                let pc_msg = midi::MidiOutputHelper::program_change(device.channel, pc);
                                                let _ = session.midi_output.send(&pc_msg);
                                            }
                                            session.active_patch = session.patch_selection.selected_patch_name();
                                        }
                                    }
                                    session.apply(Command::ClosePatchSelection);
                                }
                            }
                        }
                        KeyCode::Enter => {
                            if let Some(pc) = session.patch_selection.selected_patch() {
                                #[cfg(feature = "midi")]
                                {
                                    debug_log(&format!("[DEBUG] Sending program change: {} via {}", pc, session.patch_selection.current_device));
                                    // Look up device to get channel
                                    if let Some(device) = device_service.get_device(&session.patch_selection.current_device) {
                                        let pc_msg = midi::MidiOutputHelper::program_change(device.channel, pc);
                                        let _ = session.midi_output.send(&pc_msg);
                                    }
                                    session.active_patch = session.patch_selection.selected_patch_name();
                                }
                            }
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
                                &session.set.view.insets
                            );
                            // Account for header (3) and footer (2), and borders
                            let content_height = safe_area.height.saturating_sub(5).saturating_sub(2) as usize;
                            let content_width = safe_area.width.saturating_sub(2) as u16;
                            let lines = ui::content_lines(&session, content_width);
                            let new_offset = ui::prev_section_offset(&lines, session.display_page_offset as usize, content_height);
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
                                &session.set.view.insets
                            );
                            // Account for header (3) and footer (2), and borders
                            let content_height = safe_area.height.saturating_sub(5).saturating_sub(2) as usize;
                            let content_width = safe_area.width.saturating_sub(2) as u16;
                            let lines = ui::content_lines(&session, content_width);
                            let new_offset = ui::next_section_offset(&lines, session.display_page_offset as usize, content_height);
                            session.display_page_offset = new_offset as u16;
                        }
                        None
                    }
                    KeyCode::Char('s') if !session.settings_open && !session.patch_selection.is_active => Some(Command::OpenSettings),
                    KeyCode::Char('m') if !session.settings_open && !session.patch_selection.is_active => Some(Command::OpenPatchSelection),
                    KeyCode::Char('p') if !session.settings_open && !session.patch_selection.is_active => Some(Command::ResendProgramChange),
                    KeyCode::Char(' ') if session.settings_open => {
                        // Toggle the auto program change setting
                        session.settings.midi.auto_program_change_on_load = !session.settings.midi.auto_program_change_on_load;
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
                    if matches!(command, Command::NextSong | Command::PreviousSong | Command::NextPage | Command::PreviousPage | Command::ResendProgramChange) {
                        handle_program_change_for_song(&mut session, &device_service);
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
