/// DigiTech RP360XP effects pedal control.
///
/// The RP360XP is NOT controlled via MIDI. It enumerates as a composite USB
/// device (audio + CDC ACM serial, VID 0x1210 / PID 0x0032) and the DigiTech
/// Nexus librarian talks to it over the virtual serial port (`/dev/ttyACM*`
/// on Linux) using a framed JSON protocol.
///
/// Protocol reverse engineered from a USBPcap capture of Nexus selecting
/// user presets 1-8 (external-assets/digitech-rp360xp-program-changes.pcapng):
///
/// Frame layout (little-endian):
///   0x55           sync byte
///   u16 length     number of bytes that follow (type..checksum inclusive)
///   u16 type       0x0043 = JSON command, 0x0002 = ack
///   u16 sequence   incrementing per sender
///   payload        JSON commands: one 0x00 byte then ASCII JSON
///                  acks: single byte 0x42 ('B')
///   u8 checksum    chosen so the sum of every frame byte (including the
///                  sync byte) is congruent to 0x55 mod 256
///
/// Observed command sequence when Nexus loads user preset N:
///   ["mc",seq,"banks/user/N","preset"]    load preset N as the active preset
///   ["rc",seq,"preset"]                   read back the active preset JSON
///   ["rp",seq,"system/PRESETDIRTY"]       read the preset-dirty flag
///
/// Only the "mc" command is required to switch presets; the reads are how
/// Nexus refreshes its editor view.
///
/// Hardware findings (RP360XP on the Pi, 2026-12-08):
/// - The "banks/user/N" path index is 0-based relative to the pedal display:
///   sending banks/user/2 selects the preset the pedal shows as 3.
/// - The device deduplicates by sequence number: re-sending an already-used
///   seq is silently ignored (until the pedal power cycles). The sequence
///   counter is therefore persisted across process runs (see SEQ_STATE_FILE).
/// - The device expects its JSON frames to be acked (type 0x0002, payload
///   'B', seq echoing the device frame's seq), exactly as Nexus does.
use std::io::Read;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

/// USB vendor ID of the RP360XP, as it appears in sysfs (lowercase hex).
pub const RP360X_VENDOR_ID: &str = "1210";
/// USB product ID of the RP360XP, as it appears in sysfs (lowercase hex).
pub const RP360X_PRODUCT_ID: &str = "0032";

const SYNC: u8 = 0x55;
const FRAME_TYPE_COMMAND: u16 = 0x0043;
const FRAME_TYPE_ACK: u16 = 0x0002;
/// Device->host transport accept (payload 'C', seq echoes the host command).
const FRAME_TYPE_ACCEPT: u16 = 0x0041;
const ACK_PAYLOAD: u8 = 0x42;

/// Where the next host sequence number is persisted between process runs.
/// The device drops frames whose seq it has already seen, so one-shot CLI
/// invocations must not restart the counter at the same value.
const SEQ_STATE_FILE: &str = "/tmp/battlestations-rp360x.seq";

/// Encode one protocol frame. `payload` is everything between the sequence
/// field and the checksum.
pub fn encode_frame(frame_type: u16, seq: u16, payload: &[u8]) -> Vec<u8> {
    // type(2) + seq(2) + payload + checksum(1)
    let length = (payload.len() + 5) as u16;
    let mut frame = Vec::with_capacity(payload.len() + 8);
    frame.push(SYNC);
    frame.extend_from_slice(&length.to_le_bytes());
    frame.extend_from_slice(&frame_type.to_le_bytes());
    frame.extend_from_slice(&seq.to_le_bytes());
    frame.extend_from_slice(payload);
    let sum: u8 = frame.iter().fold(0u8, |acc, b| acc.wrapping_add(*b));
    frame.push(SYNC.wrapping_sub(sum));
    frame
}

/// Encode a JSON command frame (type 0x0043). The device expects the same
/// sequence number inside the JSON body and in the frame header.
pub fn encode_command(seq: u16, json: &str) -> Vec<u8> {
    let mut payload = Vec::with_capacity(json.len() + 1);
    payload.push(0x00);
    payload.extend_from_slice(json.as_bytes());
    encode_frame(FRAME_TYPE_COMMAND, seq, &payload)
}

/// Encode an ack frame (type 0x0002) acknowledging a device frame.
pub fn encode_ack(seq: u16) -> Vec<u8> {
    encode_frame(FRAME_TYPE_ACK, seq, &[ACK_PAYLOAD])
}

/// Command that loads the preset at raw bank path index `bank_index`
/// (0-based: banks/user/2 is the preset the pedal displays as 3).
pub fn load_user_preset_command(seq: u16, bank_index: u8) -> Vec<u8> {
    encode_command(
        seq,
        &format!("[\"mc\",{seq},\"banks/user/{bank_index}\",\"preset\"]"),
    )
}

/// Command that loads the preset the pedal displays as `pedal_preset`
/// (1-based, as shown on the pedal screen).
pub fn pedal_preset_command(seq: u16, pedal_preset: u8) -> Vec<u8> {
    load_user_preset_command(seq, pedal_preset - 1)
}

/// Command that asks the device to send back the active preset JSON.
pub fn request_active_preset_command(seq: u16) -> Vec<u8> {
    encode_command(seq, &format!("[\"rc\",{seq},\"preset\"]"))
}

/// Find the RP360XP serial port by scanning sysfs for a ttyACM device with
/// the DigiTech vendor/product IDs. Returns e.g. "/dev/ttyACM0".
pub fn find_rp360x_port() -> Option<String> {
    let entries = std::fs::read_dir("/sys/class/tty").ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.starts_with("ttyACM") {
            continue;
        }
        // /sys/class/tty/ttyACMx/device is the USB interface;
        // its parent directory is the USB device with idVendor/idProduct.
        let usb_device = entry.path().join("device").join("..");
        let read_id = |file: &str| {
            std::fs::read_to_string(usb_device.join(file))
                .map(|s| s.trim().to_lowercase())
                .unwrap_or_default()
        };
        if read_id("idVendor") == RP360X_VENDOR_ID && read_id("idProduct") == RP360X_PRODUCT_ID {
            return Some(format!("/dev/{name}"));
        }
    }
    None
}

/// A decoded frame received from the device.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub frame_type: u16,
    pub seq: u16,
    pub payload: Vec<u8>,
}

impl Frame {
    /// The ASCII JSON body of a JSON-bearing frame, if any.
    pub fn json(&self) -> Option<&str> {
        let trimmed = self.payload.strip_prefix(&[0x00][..])?;
        std::str::from_utf8(trimmed).ok()
    }
}

/// Parse complete frames from `buf`. Returns the frames and the number of
/// bytes consumed (trailing partial frames are left for the next read).
pub fn parse_frames(buf: &[u8]) -> (Vec<Frame>, usize) {
    let mut frames = Vec::new();
    let mut i = 0;
    while i < buf.len() {
        if buf[i] != SYNC {
            // Resync: skip garbage bytes.
            i += 1;
            continue;
        }
        if i + 3 > buf.len() {
            break;
        }
        let length = u16::from_le_bytes([buf[i + 1], buf[i + 2]]) as usize;
        if length < 5 {
            i += 1;
            continue;
        }
        if i + 3 + length > buf.len() {
            break; // partial frame
        }
        let body = &buf[i + 3..i + 3 + length];
        frames.push(Frame {
            frame_type: u16::from_le_bytes([body[0], body[1]]),
            seq: u16::from_le_bytes([body[2], body[3]]),
            payload: body[4..body.len() - 1].to_vec(),
        });
        i += 3 + length;
    }
    (frames, i)
}

fn load_persisted_seq() -> u16 {
    if let Ok(text) = std::fs::read_to_string(SEQ_STATE_FILE) {
        if let Ok(seq) = text.trim().parse::<u16>() {
            return seq;
        }
    }
    // No saved state (e.g. first run or cleared /tmp): seed from the clock
    // so a fresh counter is very unlikely to collide with seqs the pedal
    // has already seen in this power cycle.
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(1);
    (millis as u16) | 1
}

fn persist_seq(seq: u16) {
    let _ = std::fs::write(SEQ_STATE_FILE, seq.to_string());
}

/// Connection to an RP360XP over its CDC ACM serial port.
pub struct Rp360x {
    port: Box<dyn serialport::SerialPort>,
    seq: u16,
    rx_buf: Vec<u8>,
}

impl Rp360x {
    /// Open the pedal's serial port. Pass `None` to auto-detect via sysfs.
    pub fn open(port_path: Option<&str>) -> Result<Self> {
        let path = match port_path {
            Some(p) => p.to_string(),
            None => find_rp360x_port()
                .context("RP360XP not found (no ttyACM device with VID 1210 / PID 0032)")?,
        };
        // Baud rate is nominal; CDC ACM ignores it.
        let port = serialport::new(&path, 115_200)
            .timeout(Duration::from_millis(100))
            .open()
            .with_context(|| format!("failed to open RP360XP serial port {path}"))?;
        Ok(Self {
            port,
            seq: load_persisted_seq(),
            rx_buf: Vec::new(),
        })
    }

    fn next_seq(&mut self) -> u16 {
        let seq = self.seq;
        self.seq = self.seq.wrapping_add(1);
        persist_seq(self.seq);
        seq
    }

    /// Send a raw pre-encoded frame.
    pub fn send_frame(&mut self, frame: &[u8]) -> Result<()> {
        use std::io::Write;
        self.port
            .write_all(frame)
            .context("failed to write frame to RP360XP")?;
        self.port.flush().ok();
        Ok(())
    }

    /// Send a JSON command, consuming the next sequence number.
    /// Returns (seq, sent frame bytes).
    pub fn send_command(&mut self, json_for_seq: impl Fn(u16) -> String) -> Result<(u16, Vec<u8>)> {
        let seq = self.next_seq();
        let frame = encode_command(seq, &json_for_seq(seq));
        self.send_frame(&frame)?;
        Ok((seq, frame))
    }

    /// Load the preset shown as `pedal_preset` (1-based) on the pedal display.
    /// Returns the sent frame bytes.
    pub fn send_effect(&mut self, pedal_preset: u8) -> Result<Vec<u8>> {
        if pedal_preset == 0 {
            bail!("RP360XP pedal presets are 1-based; got 0");
        }
        let seq = self.next_seq();
        let frame = pedal_preset_command(seq, pedal_preset);
        self.send_frame(&frame)?;
        // Ack the device's response frames so its queue does not stall.
        self.process_responses(Duration::from_millis(800))?;
        Ok(frame)
    }

    /// Read device frames for up to `wait`, acking each JSON-bearing frame
    /// the way Nexus does (type 0x0002, payload 'B', echoing the frame seq).
    /// Returns all frames received.
    pub fn process_responses(&mut self, wait: Duration) -> Result<Vec<Frame>> {
        let deadline = Instant::now() + wait;
        let mut frames = Vec::new();
        let mut chunk = [0u8; 256];
        while Instant::now() < deadline {
            match self.port.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => self.rx_buf.extend_from_slice(&chunk[..n]),
                Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => {
                    if !frames.is_empty() {
                        break; // device went quiet after responding
                    }
                    continue;
                }
                Err(_) => break,
            }
            let (parsed, consumed) = parse_frames(&self.rx_buf);
            self.rx_buf.drain(..consumed);
            for frame in parsed {
                // Transport accepts (0x41) and acks (0x02) are not acked.
                if frame.frame_type != FRAME_TYPE_ACCEPT && frame.frame_type != FRAME_TYPE_ACK {
                    let ack = encode_ack(frame.seq);
                    self.send_frame(&ack)?;
                }
                frames.push(frame);
            }
        }
        Ok(frames)
    }
}

/// One-shot helper: open the pedal (auto-detecting the port if `port_path`
/// is `None`), switch to the preset shown as `pedal_preset` (1-based) on the
/// pedal display, and close the connection.
pub fn send_effect_to_rp360x(pedal_preset: u8, port_path: Option<&str>) -> Result<()> {
    let mut pedal = Rp360x::open(port_path)?;
    pedal.send_effect(pedal_preset)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    // Gold vectors below are byte-exact frames captured from the Nexus
    // librarian in external-assets/digitech-rp360xp-program-changes.pcapng.

    #[test]
    fn load_user_preset_matches_capture() {
        let frame = load_user_preset_command(115, 1);
        assert_eq!(
            hex(&frame),
            "55280043007300005b226d63222c3131352c2262616e6b732f757365722f31222c22707265736574225dc3"
        );
    }

    #[test]
    fn request_active_preset_matches_capture() {
        let frame = request_active_preset_command(116);
        assert_eq!(
            hex(&frame),
            "55190043007400005b227263222c3131362c22707265736574225d98"
        );
    }

    #[test]
    fn read_parameter_command_matches_capture() {
        let frame = encode_command(117, "[\"rp\",117,\"system/PRESETDIRTY\"]");
        assert_eq!(
            hex(&frame),
            "55250043007500005b227270222c3131372c2273797374656d2f5052455345544449525459225ddd"
        );
    }

    #[test]
    fn ack_matches_capture() {
        assert_eq!(hex(&encode_ack(117)), "550600020075004241");
    }

    #[test]
    fn checksum_makes_frame_sum_to_sync() {
        for preset in [1u8, 8, 42, 99] {
            let frame = load_user_preset_command(1000 + preset as u16, preset);
            let sum: u8 = frame.iter().fold(0u8, |acc, b| acc.wrapping_add(*b));
            assert_eq!(sum, 0x55, "frame sum must be 0x55 for preset {preset}");
        }
    }

    #[test]
    fn pedal_preset_maps_to_zero_based_bank_index() {
        // Hardware test 2026-12-08: sending banks/user/2 selected the preset
        // the pedal displays as 3, so pedal preset P -> banks/user/(P-1).
        let frame = pedal_preset_command(1, 3);
        let text = String::from_utf8_lossy(&frame);
        assert!(text.contains("banks/user/2"), "got {text:?}");
    }

    #[test]
    fn parses_device_response_from_hardware() {
        // Exact bytes the pedal returned after a preset change on the Pi:
        // a type-0x41 transport accept plus a type-0x42 ["ack",0,1] frame.
        let raw = [
            0x55, 0x06, 0x00, 0x41, 0x00, 0x01, 0x00, 0x43, 0x75, //
            0x55, 0x11, 0x00, 0x42, 0x00, 0x00, 0x00, 0x00, 0x5b, 0x22, 0x61, 0x63, 0x6b, 0x22,
            0x2c, 0x30, 0x2c, 0x31, 0x5d, 0xc9,
        ];
        let (frames, consumed) = parse_frames(&raw);
        assert_eq!(consumed, raw.len());
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].frame_type, 0x0041);
        assert_eq!(frames[0].seq, 1);
        assert_eq!(frames[0].payload, b"C");
        assert_eq!(frames[1].frame_type, 0x0042);
        assert_eq!(frames[1].seq, 0);
        assert_eq!(frames[1].json(), Some("[\"ack\",0,1]"));
    }

    #[test]
    fn parser_leaves_partial_frames_in_buffer() {
        let full = encode_ack(5);
        let mut raw = full.clone();
        raw.extend_from_slice(&full[..4]); // trailing partial frame
        let (frames, consumed) = parse_frames(&raw);
        assert_eq!(frames.len(), 1);
        assert_eq!(consumed, full.len());
    }
}
