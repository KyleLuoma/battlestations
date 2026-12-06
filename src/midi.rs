use anyhow::{anyhow, Result};
use midir::MidiInput;
use std::sync::mpsc::{channel, Receiver};
use std::thread;

use crate::session::Command;

/// MIDI note numbers and control messages that map to application commands
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiMessage {
    /// Note On/Off for navigation
    NoteOn { note: u8, velocity: u8 },
    NoteOff { note: u8 },
    /// Control change messages
    ControlChange { controller: u8, value: u8 },
    /// Program change messages
    ProgramChange { program: u8 },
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
                    Some(MidiMessage::ProgramChange {
                        program: bytes[1],
                    })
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
                    if *value > threshold {
                        Some(cmd)
                    } else {
                        None
                    }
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
        note_map.insert(55, Command::ScrollUp); // G3
        note_map.insert(57, Command::ScrollDown); // A3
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
                Err(e) => {
                    eprintln!("MIDI connection error: {e}");
                    return;
                }
            };

            // Keep the connection alive by blocking indefinitely
            loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
        });

        eprintln!("MIDI input connected");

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
        assert_eq!(
            config.note_map.get(&60).copied(),
            Some(Command::NextSong)
        );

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
}
