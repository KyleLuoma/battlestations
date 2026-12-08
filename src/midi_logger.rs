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
/// Initialize the MIDI logger
pub fn init() -> anyhow::Result<()> {
    eprintln!("[MIDI_LOGGER] Attempting to initialize...");
    
    // Try /var/log first (requires root), fall back to home directory
    let log_paths = vec![
        // "/var/log/battlestations-midi.log".to_string(), commented out by user
        dirs::home_dir()
            .map(|p| p.join(".battlestations/midi.log").to_string_lossy().to_string())
            .unwrap_or_else(|| "/tmp/battlestations-midi.log".to_string()),
        "/tmp/battlestations-midi.log".to_string(),
    ];
    
    let mut log_path = String::new();
    let mut file = None;
    
    for path in &log_paths {
        eprintln!("[MIDI_LOGGER] Trying log path: {}", path);
        
        // Create parent directories if needed
        if let Some(parent) = std::path::Path::new(path).parent() {
            if parent.to_string_lossy() != "" && parent.to_string_lossy() != "/" {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        
        match OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            Ok(f) => {
                log_path = path.clone();
                file = Some(f);
                eprintln!("[MIDI_LOGGER] ✓ Using log path: {}", path);
                break;
            }
            Err(e) => {
                eprintln!("[MIDI_LOGGER] ✗ Failed to open {}: {}", path, e);
            }
        }
    }
    
    let file = file.ok_or_else(|| {
        anyhow::anyhow!("Failed to open MIDI log at any location")
    })?;

    eprintln!("[MIDI_LOGGER] Log file opened successfully at: {}", log_path);
    eprintln!("[MIDI_LOGGER] Current user: {}", std::env::var("USER").unwrap_or_else(|_| "unknown".to_string()));
    
    // Write a test message immediately to verify file I/O
    let mut test_logger = MidiLogger { log_file: file };
    test_logger.write_log("Logger initialization started").map_err(|e| {
        eprintln!("[MIDI_LOGGER] Failed to write test message: {}", e);
        anyhow::anyhow!("Failed to write test message: {}", e)
    })?;
    eprintln!("[MIDI_LOGGER] Test message written successfully");
    
    let logger = test_logger;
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
                Err(e) => eprintln!("[MIDI_LOGGER] Failed to write startup message: {}", e),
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
