/// RP360XP testing CLI tool
/// Rapid testing of the DigiTech RP360XP serial protocol without rebuilding the main app.
/// The pedal is auto-detected by USB VID/PID (1210:0032) unless --port is given.
///
/// Usage:
///   rp360x_test find                        # Locate the pedal's serial port
///   rp360x_test encode <preset>             # Print the preset-change frame hex (no hardware)
///   rp360x_test preset <N> [--port <dev>]   # Switch to user preset N (1-based)
///   rp360x_test json '<json>' [--port <dev>]  # Send a raw JSON command ({seq} is substituted)

#[path = "../rp360x.rs"]
mod rp360x;

use std::env;
use std::time::Duration;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage(&args[0]);
        return;
    }

    match args[1].as_str() {
        "find" => find(),
        "encode" => encode(&args),
        "preset" => preset(&args),
        "json" => json(&args),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            print_usage(&args[0]);
        }
    }
}

fn print_usage(prog: &str) {
    eprintln!("RP360XP Testing Tool - serial JSON protocol debugging");
    eprintln!();
    eprintln!("Usage:");
    eprintln!("  {prog} find                          # Locate the pedal's serial port");
    eprintln!("  {prog} encode <preset>               # Print preset-change frame hex (offline)");
    eprintln!("  {prog} preset <N> [--port <dev>]     # Switch to user preset N (1-based)");
    eprintln!(
        "  {prog} json '<json>' [--port <dev>]  # Send raw JSON command ({{seq}} substituted)"
    );
    eprintln!();
    eprintln!("Examples:");
    eprintln!("  {prog} preset 4");
    eprintln!("  {prog} preset 4 --port /dev/ttyACM1");
    eprintln!("  {prog} json '[\"rc\",{{seq}},\"preset\"]'");
}

fn port_arg(args: &[String]) -> Option<String> {
    args.iter()
        .position(|a| a == "--port")
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn find() {
    match rp360x::find_rp360x_port() {
        Some(port) => println!("RP360XP found at: {port}"),
        None => eprintln!("RP360XP not found (no ttyACM device with VID 1210 / PID 0032)"),
    }
}

fn encode(args: &[String]) {
    let Some(preset) = args
        .get(2)
        .and_then(|a| a.parse::<u8>().ok())
        .filter(|n| *n > 0)
    else {
        eprintln!("Usage: rp360x_test encode <pedal preset 1-99>");
        return;
    };
    let frame = rp360x::pedal_preset_command(1, preset);
    println!("Frame for pedal preset {preset} (seq 1): {}", hex(&frame));
}

fn open(args: &[String]) -> Option<rp360x::Rp360x> {
    let port = port_arg(args);
    match rp360x::Rp360x::open(port.as_deref()) {
        Ok(pedal) => Some(pedal),
        Err(e) => {
            eprintln!("Error: {e:#}");
            None
        }
    }
}

fn preset(args: &[String]) {
    let Some(n) = args
        .get(2)
        .and_then(|a| a.parse::<u8>().ok())
        .filter(|n| *n > 0)
    else {
        eprintln!("Usage: rp360x_test preset <N 1-99> [--port <dev>]");
        return;
    };
    let Some(mut pedal) = open(args) else { return };
    match pedal.send_effect(n) {
        Ok(frame) => {
            println!("SEND: pedal preset {n} [{}]", hex(&frame));
            // send_effect already read and acked the device's response;
            // show anything else that trickles in.
            match pedal.process_responses(Duration::from_millis(400)) {
                Ok(frames) => print_frames(&frames),
                Err(e) => eprintln!("Error reading response: {e:#}"),
            }
        }
        Err(e) => eprintln!("Error sending: {e:#}"),
    }
}

fn json(args: &[String]) {
    let Some(template) = args.get(2) else {
        eprintln!("Usage: rp360x_test json '<json with {{seq}}>' [--port <dev>]");
        return;
    };
    let template = template.clone();
    let Some(mut pedal) = open(args) else { return };
    match pedal.send_command(|seq| template.replace("{seq}", &seq.to_string())) {
        Ok((seq, frame)) => {
            println!("SEND seq={seq}: [{}]", hex(&frame));
            match pedal.process_responses(Duration::from_millis(1500)) {
                Ok(frames) => print_frames(&frames),
                Err(e) => eprintln!("Error reading response: {e:#}"),
            }
        }
        Err(e) => eprintln!("Error sending: {e:#}"),
    }
}

fn print_frames(frames: &[rp360x::Frame]) {
    if frames.is_empty() {
        println!("RECV: (no frames within timeout)");
        return;
    }
    for f in frames {
        match f.json() {
            Some(json) => println!("RECV type=0x{:04x} seq={} json={json}", f.frame_type, f.seq),
            None => println!(
                "RECV type=0x{:04x} seq={} payload=[{}]",
                f.frame_type,
                f.seq,
                hex(&f.payload)
            ),
        }
    }
}
