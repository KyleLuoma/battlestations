use anyhow::{Result, anyhow};
use midir::{MidiInput, MidiOutput};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::thread;

use crate::midi_logger;
use crate::session::Command;

/// MIDI note numbers and control messages that map to application commands
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiMessage {
    /// Note On/Off for navigation
    NoteOn {
        note: u8,
        velocity: u8,
    },
    NoteOff {
        note: u8,
    },
    /// Control change messages
    ControlChange {
        controller: u8,
        value: u8,
    },
    /// Program change messages
    ProgramChange {
        program: u8,
    },
}

impl MidiMessage {
    /// Parse raw MIDI byte sequence into a MidiMessage
    fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.is_empty() {
            return None;
        }

        let status = bytes[0] & 0xF0;
        match status {
            0x90 => {
                // Note On
                if bytes.len() >= 3 {
                    Some(MidiMessage::NoteOn {
                        note: bytes[1],
                        velocity: bytes[2],
                    })
                } else {
                    None
                }
            }
            0x80 => {
                // Note Off
                if bytes.len() >= 2 {
                    Some(MidiMessage::NoteOff { note: bytes[1] })
                } else {
                    None
                }
            }
            0xB0 => {
                // Control Change
                if bytes.len() >= 3 {
                    Some(MidiMessage::ControlChange {
                        controller: bytes[1],
                        value: bytes[2],
                    })
                } else {
                    None
                }
            }
            0xC0 => {
                // Program Change
                if bytes.len() >= 2 {
                    Some(MidiMessage::ProgramChange { program: bytes[1] })
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Convert MIDI message to application command (if applicable)
    pub fn to_command(&self, config: &MidiConfig) -> Option<Command> {
        match self {
            MidiMessage::NoteOn { note, velocity } if *velocity > 0 => {
                config.note_map.get(note).copied()
            }
            MidiMessage::ControlChange { controller, value } => {
                config.cc_map.get(controller).and_then(|&(threshold, cmd)| {
                    if *value > threshold { Some(cmd) } else { None }
                })
            }
            _ => None,
        }
    }
}

/// MIDI input configuration mapping notes and CC messages to commands
#[derive(Debug, Clone)]
pub struct MidiConfig {
    /// Map MIDI note numbers to application commands
    pub note_map: std::collections::HashMap<u8, Command>,
    /// Map MIDI CC numbers to (threshold, command) pairs
    /// Only triggers command if value > threshold
    pub cc_map: std::collections::HashMap<u8, (u8, Command)>,
}

impl Default for MidiConfig {
    fn default() -> Self {
        let mut note_map = std::collections::HashMap::new();
        let mut cc_map = std::collections::HashMap::new();

        // Default Novation FL Key 2 mapping (white keys from C3 to C4)
        // C3 = 48, D3 = 50, E3 = 52, F3 = 53, G3 = 55, A3 = 57, B3 = 59, C4 = 60
        note_map.insert(48, Command::PreviousSong); // C3
        note_map.insert(50, Command::NextSong); // D3
        note_map.insert(52, Command::PreviousPage); // E3
        note_map.insert(53, Command::NextPage); // F3
        // G3 (55) and A3 (57) reserved for future use
        note_map.insert(59, Command::ToggleCard); // B3
        note_map.insert(60, Command::NextSong); // C4 (duplicate for alternate access)

        // CC mapping (using threshold of 64 for on/off style pedals)
        cc_map.insert(1, (64, Command::PreviousSong)); // Modulation wheel
        cc_map.insert(7, (64, Command::NextSong)); // Volume

        Self { note_map, cc_map }
    }
}

/// MIDI input handler running in separate thread
pub struct MidiHandler {
    receiver: Receiver<MidiMessage>,
    _thread_handle: std::thread::JoinHandle<()>,
}

impl MidiHandler {
    /// Create a new MIDI input handler connected to the first available MIDI input device
    pub fn new() -> Result<Self> {
        let midi_in = MidiInput::new("battlestations")?;

        // Try to find and use the first available input port
        let in_ports = midi_in.ports();
        let in_port = in_ports
            .first()
            .ok_or_else(|| anyhow!("No MIDI input devices found"))?
            .clone();

        let (tx, rx) = channel();

        let _thread_handle = thread::spawn(move || {
            let _connection = match midi_in.connect(
                &in_port,
                "battlestations-input",
                move |_stamp, bytes, _| {
                    if let Some(msg) = MidiMessage::from_bytes(bytes) {
                        let _ = tx.send(msg);
                    }
                },
                (),
            ) {
                Ok(conn) => conn,
                Err(_e) => {
                    // Silently fail - MIDI is optional
                    return;
                }
            };

            // Keep the connection alive by blocking indefinitely
            loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
        });

        Ok(Self {
            receiver: rx,
            _thread_handle,
        })
    }

    /// Try to receive a MIDI message without blocking
    pub fn try_recv(&self) -> Option<MidiMessage> {
        self.receiver.try_recv().ok()
    }
}

/// MIDI output helper for sending MIDI messages to devices
/// Can be extended to support multiple output ports and routing
pub struct MidiOutputHelper;

impl MidiOutputHelper {
    /// System Exclusive reset message - currently disabled to avoid GM mode
    /// The previous implementation sent F0 7E 7F 09 01 F7 which is the GM1 System On
    /// message per the RD-700 manual, switching the device to General MIDI mode.
    /// Since we want to preserve the device's native mode, we skip initialization.
    pub fn device_initialization() -> Vec<u8> {
        // No initialization - devices work with direct program changes
        vec![]
    }

    /// All notes off message to ensure clean state
    pub fn all_notes_off(channel: u8) -> Vec<u8> {
        let status = 0xB0 | (channel & 0x0F);
        vec![status, 0x7B, 0x00] // CC 123, value 0
    }

    /// Format a program change message for a device
    /// Returns the bytes to send: [status, program]
    pub fn program_change(channel: u8, program: u8) -> Vec<u8> {
        let status = 0xC0 | (channel & 0x0F);
        vec![status, program & 0x7F]
    }

    /// Format a control change message
    /// Returns the bytes to send: [status, controller, value]
    pub fn control_change(channel: u8, controller: u8, value: u8) -> Vec<u8> {
        let status = 0xB0 | (channel & 0x0F);
        vec![status, controller & 0x7F, value & 0x7F]
    }

    /// Format bank select + program change sequence
    /// Some devices (like Roland RD-700) require bank selection before program change
    /// Returns all bytes needed: [CC0 (MSB), CC32 (LSB), Program Change]
    pub fn program_change_with_bank(
        channel: u8,
        bank_msb: u8,
        bank_lsb: u8,
        program: u8,
    ) -> Vec<u8> {
        let mut bytes = Vec::new();

        // CC 0 (Bank Select MSB)
        let cc_status = 0xB0 | (channel & 0x0F);
        bytes.push(cc_status);
        bytes.push(0x00); // CC 0
        bytes.push(bank_msb & 0x7F);

        // CC 32 (Bank Select LSB)
        bytes.push(cc_status);
        bytes.push(0x20); // CC 32
        bytes.push(bank_lsb & 0x7F);

        // Program Change
        let pc_status = 0xC0 | (channel & 0x0F);
        bytes.push(pc_status);
        bytes.push(program & 0x7F);

        bytes
    }

    /// Format a note on message
    /// Returns the bytes to send: [status, note, velocity]
    pub fn note_on(channel: u8, note: u8, velocity: u8) -> Vec<u8> {
        let status = 0x90 | (channel & 0x0F);
        vec![status, note & 0x7F, velocity & 0x7F]
    }

    /// Format a note off message
    /// Returns the bytes to send: [status, note, velocity]
    pub fn note_off(channel: u8, note: u8, velocity: u8) -> Vec<u8> {
        let status = 0x80 | (channel & 0x0F);
        vec![status, note & 0x7F, velocity & 0x7F]
    }
}

/// MIDI output port manager for sending messages to devices
/// Wraps midir::MidiOutput and handles connection state
pub struct MidiOutputPort {
    connection: Option<Arc<Mutex<midir::MidiOutputConnection>>>,
    port_name: Option<String>,
}

impl MidiOutputPort {
    /// Create a new MIDI output port manager
    pub fn new() -> Self {
        Self {
            connection: None,
            port_name: None,
        }
    }

    /// Connect to a MIDI output port by name
    /// Returns Ok(()) on success or error if connection failed
    pub fn connect(&mut self, port_name: &str) -> Result<()> {
        let midi_out = MidiOutput::new("battlestations-output")?;

        // Log available ports for debugging
        let ports = midi_out.ports();
        let _ = midi_logger::log_midi_event(
            &format!("Available MIDI output ports: {}", ports.len()),
            None,
        );
        for (i, port) in ports.iter().enumerate() {
            if let Ok(name) = midi_out.port_name(port) {
                let _ = midi_logger::log_midi_event(&format!("  Port {}: {}", i, name), None);
            }
        }

        // Find port by name
        let port = ports
            .iter()
            .position(|p| {
                midi_out
                    .port_name(p)
                    .map(|name| name.contains(port_name))
                    .unwrap_or(false)
            })
            .ok_or_else(|| anyhow!("MIDI output port '{}' not found", port_name))?;

        let _ = midi_logger::log_port_connection(port_name, "attempting_connection");

        let connection = midi_out
            .connect(&ports[port], "battlestations-output")
            .map_err(|e| anyhow!("Failed to connect to MIDI port: {}", e))?;
        self.connection = Some(Arc::new(Mutex::new(connection)));
        self.port_name = Some(port_name.to_string());

        let _ = midi_logger::log_port_connection(port_name, "connected_successfully");

        // Send device initialization sequence to wake up the MIDI interface
        // This ensures power is available on the MIDI Out connector
        let init_msg = MidiOutputHelper::device_initialization();
        if !init_msg.is_empty() {
            if let Err(e) = self.send(&init_msg) {
                let _ = midi_logger::log_midi_event(&format!("DEVICE_INIT_FAILED: {}", e), None);
            } else {
                let _ = midi_logger::log_midi_event(
                    "DEVICE_INITIALIZATION: SysEx reset sent",
                    Some(&init_msg),
                );
            }
        }
        Ok(())
    }

    /// Send raw MIDI bytes to the connected port
    /// Returns Ok(()) on success or error if not connected
    pub fn send(&self, bytes: &[u8]) -> Result<()> {
        if let Some(conn) = &self.connection {
            let mut connection = conn
                .lock()
                .map_err(|e| anyhow!("Failed to acquire MIDI lock: {}", e))?;
            let _ = midi_logger::log_raw_send(&format!("Sending {} bytes", bytes.len()), bytes);
            connection.send(bytes).map_err(|e| {
                let _ = midi_logger::log_midi_event(&format!("SEND_ERROR: {}", e), None);
                anyhow!("Failed to send MIDI: {}", e)
            })?;
            Ok(())
        } else {
            let _ = midi_logger::log_midi_event(
                "SEND_ERROR: Not connected to any MIDI output port",
                None,
            );
            Err(anyhow!("Not connected to any MIDI output port"))
        }
    }

    /// Send bank select (CC 0 and CC 32) followed by program change with delays
    /// This sends three separate MIDI messages with 20ms delay between each
    /// Returns Ok(()) on success or error if not connected
    pub fn send_program_change_with_bank(
        &self,
        channel: u8,
        bank_msb: u8,
        bank_lsb: u8,
        program: u8,
    ) -> Result<()> {
        // Send CC 0 (Bank Select MSB)
        let cc0_msg = MidiOutputHelper::control_change(channel, 0x00, bank_msb);
        self.send(&cc0_msg)?;

        // Wait 20ms before sending CC 32
        thread::sleep(std::time::Duration::from_millis(20));

        // Send CC 32 (Bank Select LSB)
        let cc32_msg = MidiOutputHelper::control_change(channel, 0x20, bank_lsb);
        self.send(&cc32_msg)?;

        // Wait 20ms before sending Program Change
        thread::sleep(std::time::Duration::from_millis(20));

        // Send Program Change
        let pc_msg = MidiOutputHelper::program_change(channel, program);
        self.send(&pc_msg)?;

        Ok(())
    }

    /// Check if the port is connected
    pub fn is_connected(&self) -> bool {
        self.connection.is_some()
    }

    /// Get the name of the connected port
    pub fn port_name(&self) -> Option<&str> {
        self.port_name.as_deref()
    }
}

impl Default for MidiOutputPort {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midi_message_parsing() {
        // Note On middle C with velocity 100
        let bytes = [0x90, 60, 100];
        let msg = MidiMessage::from_bytes(&bytes);
        assert_eq!(
            msg,
            Some(MidiMessage::NoteOn {
                note: 60,
                velocity: 100
            })
        );

        // Control Change (CC) on controller 7 with value 127
        let bytes = [0xB0, 7, 127];
        let msg = MidiMessage::from_bytes(&bytes);
        assert_eq!(
            msg,
            Some(MidiMessage::ControlChange {
                controller: 7,
                value: 127
            })
        );

        // Program Change to program 42
        let bytes = [0xC0, 42];
        let msg = MidiMessage::from_bytes(&bytes);
        assert_eq!(msg, Some(MidiMessage::ProgramChange { program: 42 }));
    }

    #[test]
    fn default_midi_config_mapping() {
        let config = MidiConfig::default();

        // Test note mapping
        assert_eq!(
            config.note_map.get(&48).copied(),
            Some(Command::PreviousSong)
        );
        assert_eq!(config.note_map.get(&60).copied(), Some(Command::NextSong));

        // Test CC mapping
        assert!(config.cc_map.contains_key(&7));
    }

    #[test]
    fn midi_to_command_mapping() {
        let config = MidiConfig::default();

        // Note On with velocity should map to command
        let msg = MidiMessage::NoteOn {
            note: 48,
            velocity: 100,
        };
        assert_eq!(msg.to_command(&config), Some(Command::PreviousSong));

        // Note On with zero velocity (Note Off) should not map
        let msg = MidiMessage::NoteOn {
            note: 48,
            velocity: 0,
        };
        assert_eq!(msg.to_command(&config), None);

        // CC with value > threshold should map
        let msg = MidiMessage::ControlChange {
            controller: 7,
            value: 100,
        };
        assert_eq!(msg.to_command(&config), Some(Command::NextSong));

        // CC with value <= threshold should not map
        let msg = MidiMessage::ControlChange {
            controller: 7,
            value: 50,
        };
        assert_eq!(msg.to_command(&config), None);
    }

    #[test]
    fn midi_output_helper_formatting() {
        // Test program change formatting
        let pc = MidiOutputHelper::program_change(0, 42);
        assert_eq!(pc, vec![0xC0, 42]);

        // Test control change formatting
        let cc = MidiOutputHelper::control_change(0, 7, 100);
        assert_eq!(cc, vec![0xB0, 7, 100]);

        // Test note on formatting
        let no = MidiOutputHelper::note_on(0, 60, 127);
        assert_eq!(no, vec![0x90, 60, 127]);

        // Test note off formatting
        let nf = MidiOutputHelper::note_off(0, 60, 64);
        assert_eq!(nf, vec![0x80, 60, 64]);

        // Test channel offset
        let pc_ch2 = MidiOutputHelper::program_change(1, 10);
        assert_eq!(pc_ch2, vec![0xC1, 10]);

        // Test value masking
        let cc_masked = MidiOutputHelper::control_change(0, 200, 300);
        assert_eq!(cc_masked, vec![0xB0, 72, 44]); // 200 & 0x7F = 72, 300 & 0x7F = 44
    }

    #[test]
    fn midi_device_initialization() {
        // Test device initialization message
        let init = MidiOutputHelper::device_initialization();
        // Device initialization is now empty to avoid GM mode
        assert_eq!(init, vec![]);

        // Test all notes off
        let anof = MidiOutputHelper::all_notes_off(0);
        assert_eq!(anof, vec![0xB0, 0x7B, 0x00]);

        // Test all notes off on different channel
        let anof_ch3 = MidiOutputHelper::all_notes_off(3);
        assert_eq!(anof_ch3, vec![0xB3, 0x7B, 0x00]);
    }
}
