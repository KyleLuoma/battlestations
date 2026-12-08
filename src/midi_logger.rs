use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Mutex;
use once_cell::sync::Lazy;
use chrono::Local;

/// Global MIDI logger for outbound messages
static MIDI_LOGGER: Lazy<Mutex<Option<MidiLogger>>> = Lazy::new(|| Mutex::new(None));

struct MidiLogger {
    log_file: std::fs::File,
}

impl MidiLogger {
    fn write_log(&mut self, message: &str) -> std::io::Result<()> {
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        writeln!(self.log_file, "[{}] {}", timestamp, message)?;
        self.log_file.flush()?;
        Ok(())
    }
}

/// Initialize the MIDI logger
pub fn init() -> anyhow::Result<()> {
    eprintln!("[MIDI_LOGGER] Attempting to initialize...");
    
    let log_path = "/var/log/battlestations-midi.log";
    eprintln!("[MIDI_LOGGER] Log path: {}", log_path);
    
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
        .map_err(|e| {
            eprintln!("[MIDI_LOGGER] Failed to open log file: {}", e);
            anyhow::anyhow!("Failed to open MIDI log at {}: {}", log_path, e)
        })?;

    eprintln!("[MIDI_LOGGER] Log file opened successfully");
    
    let logger = MidiLogger { log_file: file };
    {
        let mut global_logger = MIDI_LOGGER.lock().map_err(|e| {
            eprintln!("[MIDI_LOGGER] Failed to lock logger: {}", e);
            anyhow::anyhow!("Failed to lock MIDI logger: {}", e)
        })?;
        *global_logger = Some(logger);
        eprintln!("[MIDI_LOGGER] Logger stored in global state");
    } // Drop the guard here
    
    eprintln!("[MIDI_LOGGER] Logger initialized, writing startup message...");
    
    // Write startup message directly (can now safely lock again since previous guard is dropped)
    if let Ok(mut guard) = MIDI_LOGGER.lock() {
        if let Some(logger) = guard.as_mut() {
            let result = logger.write_log("=== Battlestations MIDI Logger Started ===");
            match result {
                Ok(_) => eprintln!("MIDI: === Battlestations MIDI Logger Started ==="),
                Err(e) => eprintln!("MIDI_LOGGER] Failed to write startup message: {}", e),
            }
        } else {
            eprintln!("[MIDI_LOGGER] WARNING: Logger is None after storing!");
        }
    } else {
        eprintln!("[MIDI_LOGGER] WARNING: Failed to lock logger for startup message");
    }
    
    eprintln!("[MIDI_LOGGER] Initialization complete!");
    Ok(())
}

/// Log a MIDI event with optional raw bytes
pub fn log_midi_event(message: &str, bytes: Option<&[u8]>) -> anyhow::Result<()> {
    let mut global_logger = MIDI_LOGGER.lock()
        .map_err(|e| anyhow::anyhow!("Failed to lock MIDI logger: {}", e))?;
    
    if let Some(logger) = global_logger.as_mut() {
        let full_message = if let Some(b) = bytes {
            format!("{} [bytes: {}]", message, format_midi_bytes(b))
        } else {
            message.to_string()
        };
        
        logger.write_log(&full_message)
            .map_err(|e| anyhow::anyhow!("Failed to write to MIDI log: {}", e))?;
        
        // Also print to stderr for immediate feedback
        eprintln!("MIDI: {}", full_message);
    }
    
    Ok(())
}

/// Format MIDI bytes for logging
fn format_midi_bytes(bytes: &[u8]) -> String {
    bytes.iter()
        .map(|b| format!("0x{:02X}", b))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Log program change message
pub fn log_program_change(channel: u8, program: u8, patch_name: &str, device_name: &str) -> anyhow::Result<()> {
    let status = 0xC0 | (channel & 0x0F);
    let program_masked = program & 0x7F;
    let bytes = vec![status, program_masked];
    
    let message = format!(
        "PROGRAM_CHANGE: device='{}' channel={} program={:3} name='{}' bytes=[0x{:02X} 0x{:02X}]",
        device_name, channel, program, patch_name, status, program_masked
    );
    
    log_midi_event(&message, Some(&bytes))?;
    Ok(())
}

/// Log port connection event
pub fn log_port_connection(port_name: &str, event: &str) -> anyhow::Result<()> {
    let message = format!("PORT_CONNECTION: port='{}' event='{}'", port_name, event);
    log_midi_event(&message, None)?;
    Ok(())
}

/// Log raw send event
pub fn log_raw_send(message: &str, bytes: &[u8]) -> anyhow::Result<()> {
    log_midi_event(&format!("RAW_SEND: {}", message), Some(bytes))?;
    Ok(())
}
