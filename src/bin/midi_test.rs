/// Lightweight MIDI testing CLI tool
/// Allows rapid testing of MIDI messages without rebuilding the main app
///
/// Usage:
///   midi_test list                    # List available MIDI ports
///   midi_test <port_number> pc <ch> <prog>   # Send Program Change (channel 1-16, program 0-127)
///   midi_test <port_number> cc <ch> <cc> <val>  # Send Control Change (channel 1-16, CC 0-127, value 0-127)
///   midi_test <port_number> bank_select <ch> <msb> <lsb>  # Send bank select (3-message sequence)
///   midi_test <port_number> raw <bytes...>  # Send raw hex bytes (e.g., 0xC1 0x20)
///   midi_test <port_number> interactive     # Interactive mode
use midir::{MidiOutput, MidiOutputPort};
use std::env;
use std::io::{self, Write};

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        1 => print_usage(&args[0]),
        2 => {
            if args[1] == "list" {
                list_ports();
            } else if args[1] == "interactive" {
                eprintln!("Error: port number required for interactive mode");
                eprintln!("Usage: {} <port_number> interactive", args[0]);
            } else {
                eprintln!("Unknown command: {}", args[1]);
                print_usage(&args[0]);
            }
        }
        _ => {
            let port_idx: usize = match args[1].parse() {
                Ok(n) => n,
                Err(_) => {
                    eprintln!("Error: First argument must be a port number or 'list'");
                    return;
                }
            };

            let command = &args[2];
            match command.as_str() {
                "list" => list_ports(),
                "pc" => send_program_change(&args, port_idx),
                "cc" => send_control_change(&args, port_idx),
                "bank_select" => send_bank_select(&args, port_idx),
                "raw" => send_raw(&args, port_idx),
                "interactive" => interactive_mode(port_idx),
                _ => {
                    eprintln!("Unknown command: {}", command);
                    print_usage(&args[0]);
                }
            }
        }
    }
}

fn print_usage(prog_name: &str) {
    eprintln!("MIDI Testing Tool - Rapid protocol debugging without rebuilds");
    eprintln!();
    eprintln!("Usage:");
    eprintln!(
        "  {} list                                      # List MIDI ports",
        prog_name
    );
    eprintln!(
        "  {} <port> pc <ch> <prog>                     # Program Change (ch 1-16, prog 0-127)",
        prog_name
    );
    eprintln!(
        "  {} <port> cc <ch> <cc> <val>                # Control Change (ch 1-16, cc/val 0-127)",
        prog_name
    );
    eprintln!(
        "  {} <port> bank_select <ch> <msb> <lsb>      # Bank Select sequence",
        prog_name
    );
    eprintln!(
        "  {} <port> raw <0xBB> <0xCC> ...             # Raw hex bytes",
        prog_name
    );
    eprintln!(
        "  {} <port> interactive                        # Interactive mode",
        prog_name
    );
    eprintln!();
    eprintln!("Examples:");
    eprintln!("  {} list", prog_name);
    eprintln!(
        "  {} 1 pc 1 32                # Send PC 32 to Roland (channel 1)",
        prog_name
    );
    eprintln!(
        "  {} 1 bank_select 1 0 1      # Send bank select MSB=0 LSB=1 to channel 1",
        prog_name
    );
    eprintln!(
        "  {} 1 raw 0xB1 0x00 0x01 0xC1 0x20  # Send 5 raw bytes",
        prog_name
    );
}

fn list_ports() {
    let midi_out = match MidiOutput::new("battlestations-test") {
        Ok(out) => out,
        Err(e) => {
            eprintln!("Error creating MIDI output: {}", e);
            return;
        }
    };

    let port_count = midi_out.ports().len();
    println!("Available MIDI output ports: {}", port_count);

    for (i, port) in midi_out.ports().iter().enumerate() {
        match midi_out.port_name(port) {
            Ok(name) => println!("  Port {}: {}", i, name),
            Err(e) => eprintln!("  Port {}: Error - {}", i, e),
        }
    }

    if port_count == 0 {
        eprintln!("\nNo MIDI ports found!");
    }
}

fn send_program_change(args: &[String], port_idx: usize) {
    if args.len() < 5 {
        eprintln!("Error: program change requires channel and program number");
        eprintln!("Usage: midi_test <port> pc <channel> <program>");
        eprintln!("Example: midi_test 1 pc 1 32");
        return;
    }

    let channel = match parse_u8(&args[3]) {
        Some(ch) if ch >= 1 && ch <= 16 => ch - 1,
        _ => {
            eprintln!("Error: channel must be 1-16");
            return;
        }
    };

    let program = match parse_u8(&args[4]) {
        Some(p) if p <= 127 => p,
        _ => {
            eprintln!("Error: program must be 0-127");
            return;
        }
    };

    let status = 0xC0 | channel;
    let bytes = vec![status, program];

    send_midi_bytes(&bytes, port_idx);
}

fn send_control_change(args: &[String], port_idx: usize) {
    if args.len() < 6 {
        eprintln!("Error: control change requires channel, CC number, and value");
        eprintln!("Usage: midi_test <port> cc <channel> <cc_num> <value>");
        eprintln!("Example: midi_test 1 cc 1 7 100");
        return;
    }

    let channel = match parse_u8(&args[3]) {
        Some(ch) if ch >= 1 && ch <= 16 => ch - 1,
        _ => {
            eprintln!("Error: channel must be 1-16");
            return;
        }
    };

    let cc_num = match parse_u8(&args[4]) {
        Some(cc) if cc <= 127 => cc,
        _ => {
            eprintln!("Error: CC number must be 0-127");
            return;
        }
    };

    let value = match parse_u8(&args[5]) {
        Some(v) if v <= 127 => v,
        _ => {
            eprintln!("Error: value must be 0-127");
            return;
        }
    };

    let status = 0xB0 | channel;
    let bytes = vec![status, cc_num, value];

    send_midi_bytes(&bytes, port_idx);
}

fn send_bank_select(args: &[String], port_idx: usize) {
    if args.len() < 6 {
        eprintln!("Error: bank_select requires channel, MSB, and LSB");
        eprintln!("Usage: midi_test <port> bank_select <channel> <msb> <lsb>");
        eprintln!("Example: midi_test 1 bank_select 1 0 1");
        return;
    }

    let channel = match parse_u8(&args[3]) {
        Some(ch) if ch >= 1 && ch <= 16 => ch - 1,
        _ => {
            eprintln!("Error: channel must be 1-16");
            return;
        }
    };

    let msb = match parse_u8(&args[4]) {
        Some(m) if m <= 127 => m,
        _ => {
            eprintln!("Error: MSB must be 0-127");
            return;
        }
    };

    let lsb = match parse_u8(&args[5]) {
        Some(l) if l <= 127 => l,
        _ => {
            eprintln!("Error: LSB must be 0-127");
            return;
        }
    };

    // Bank select sequence: CC 0 (MSB), CC 32 (LSB), then typically PC
    let cc_status = 0xB0 | channel;
    let mut bytes = vec![
        cc_status, 0x00, msb, // CC 0 (bank MSB)
        cc_status, 0x20, lsb, // CC 32 (bank LSB)
    ];

    println!("Bank select sequence:");
    println!(
        "  CC 0 (MSB):  {:02X} {:02X} {:02X}",
        bytes[0], bytes[1], bytes[2]
    );
    println!(
        "  CC 32 (LSB): {:02X} {:02X} {:02X}",
        bytes[3], bytes[4], bytes[5]
    );

    send_midi_bytes(&bytes, port_idx);
}

fn send_raw(args: &[String], port_idx: usize) {
    if args.len() < 4 {
        eprintln!("Error: raw requires at least one byte");
        eprintln!("Usage: midi_test <port> raw <0xBB> <0xCC> ...");
        eprintln!("Example: midi_test 1 raw 0xC1 0x20");
        return;
    }

    let mut bytes = Vec::new();
    for arg in &args[3..] {
        match parse_hex_u8(arg) {
            Some(b) => bytes.push(b),
            None => {
                eprintln!("Error: invalid byte format '{}' (use 0xHH or decimal)", arg);
                return;
            }
        }
    }

    send_midi_bytes(&bytes, port_idx);
}

fn interactive_mode(port_idx: usize) {
    let midi_out = match MidiOutput::new("battlestations-test") {
        Ok(out) => out,
        Err(e) => {
            eprintln!("Error creating MIDI output: {}", e);
            return;
        }
    };

    let ports = midi_out.ports();
    if port_idx >= ports.len() {
        eprintln!("Error: port {} not found", port_idx);
        list_ports();
        return;
    }

    let port = &ports[port_idx];
    let port_name = midi_out
        .port_name(port)
        .unwrap_or_else(|_| format!("Port {}", port_idx));

    let mut connection = match midi_out.connect(port, &format!("battlestations-test-{}", port_idx))
    {
        Ok(conn) => conn,
        Err(e) => {
            eprintln!("Error connecting to port: {}", e);
            return;
        }
    };

    println!("Connected to: {}", port_name);
    println!("Interactive MIDI mode. Type 'help' for commands.");
    println!();

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            break;
        }

        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        let parts: Vec<&str> = input.split_whitespace().collect();
        match parts.get(0).map(|s| *s) {
            Some("help") => print_interactive_help(),
            Some("quit") | Some("exit") => break,
            Some("list") => println!("Connected to port {}: {}", port_idx, port_name),
            Some("pc") => {
                if parts.len() >= 3 {
                    if let (Some(ch), Some(prog)) = (parse_u8(parts[1]), parse_u8(parts[2])) {
                        if ch >= 1 && ch <= 16 && prog <= 127 {
                            let status = 0xC0 | (ch - 1);
                            let bytes = vec![status, prog];
                            send_on_connection(&mut connection, &bytes);
                            continue;
                        }
                    }
                }
                eprintln!("Usage: pc <channel 1-16> <program 0-127>");
            }
            Some("cc") => {
                if parts.len() >= 4 {
                    if let (Some(ch), Some(cc), Some(val)) =
                        (parse_u8(parts[1]), parse_u8(parts[2]), parse_u8(parts[3]))
                    {
                        if ch >= 1 && ch <= 16 && cc <= 127 && val <= 127 {
                            let status = 0xB0 | (ch - 1);
                            let bytes = vec![status, cc, val];
                            send_on_connection(&mut connection, &bytes);
                            continue;
                        }
                    }
                }
                eprintln!("Usage: cc <channel 1-16> <cc 0-127> <value 0-127>");
            }
            Some("raw") => {
                if parts.len() > 1 {
                    let mut bytes = Vec::new();
                    let mut valid = true;
                    for byte_str in &parts[1..] {
                        match parse_hex_u8(byte_str) {
                            Some(b) => bytes.push(b),
                            None => {
                                eprintln!("Invalid byte: {}", byte_str);
                                valid = false;
                                break;
                            }
                        }
                    }
                    if valid && !bytes.is_empty() {
                        send_on_connection(&mut connection, &bytes);
                        continue;
                    }
                }
                eprintln!("Usage: raw <0xBB> <0xCC> ... (hex bytes)");
            }
            Some("bank") => {
                if parts.len() >= 4 {
                    if let (Some(ch), Some(msb), Some(lsb)) =
                        (parse_u8(parts[1]), parse_u8(parts[2]), parse_u8(parts[3]))
                    {
                        if ch >= 1 && ch <= 16 && msb <= 127 && lsb <= 127 {
                            let cc_status = 0xB0 | (ch - 1);
                            let bytes = vec![cc_status, 0x00, msb, cc_status, 0x20, lsb];
                            send_on_connection(&mut connection, &bytes);
                            continue;
                        }
                    }
                }
                eprintln!("Usage: bank <channel 1-16> <msb 0-127> <lsb 0-127>");
            }
            Some(cmd) => eprintln!("Unknown command: '{}' (type 'help')", cmd),
            None => {}
        }
    }

    println!("Disconnected.");
}

fn print_interactive_help() {
    println!("Interactive MIDI Commands:");
    println!("  pc <ch> <prog>         Send Program Change (ch 1-16, prog 0-127)");
    println!("  cc <ch> <cc> <val>     Send Control Change (ch 1-16, cc 0-127, val 0-127)");
    println!("  bank <ch> <msb> <lsb>  Send Bank Select (ch 1-16, msb/lsb 0-127)");
    println!("  raw <0xBB> <0xCC> ...  Send raw hex bytes");
    println!("  list                   Show current connection info");
    println!("  help                   Show this help");
    println!("  quit, exit              Exit interactive mode");
}

fn send_midi_bytes(bytes: &[u8], port_idx: usize) {
    let midi_out = match MidiOutput::new("battlestations-test") {
        Ok(out) => out,
        Err(e) => {
            eprintln!("Error creating MIDI output: {}", e);
            return;
        }
    };

    let ports = midi_out.ports();
    if port_idx >= ports.len() {
        eprintln!("Error: port {} not found", port_idx);
        list_ports();
        return;
    }

    let port = &ports[port_idx];
    let port_name = midi_out
        .port_name(port)
        .unwrap_or_else(|_| format!("Port {}", port_idx));

    match midi_out.connect(port, &format!("battlestations-test-{}", port_idx)) {
        Ok(mut connection) => {
            send_on_connection(&mut connection, bytes);
        }
        Err(e) => {
            eprintln!("Error connecting to port: {}", e);
        }
    }
}

fn send_on_connection(connection: &mut midir::MidiOutputConnection, bytes: &[u8]) {
    // Format bytes for display
    let hex_string = bytes
        .iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .join(" ");

    // Parse and display what we're sending
    if bytes.len() >= 2 {
        let status = bytes[0];
        let status_type = status >> 4;

        match status_type {
            0xC => {
                let channel = (status & 0x0F) + 1;
                let program = bytes[1];
                println!(
                    "SEND: Program Change - Channel {} Program {} [{}]",
                    channel, program, hex_string
                );
            }
            0xB => {
                let channel = (status & 0x0F) + 1;
                if bytes.len() >= 3 {
                    let cc = bytes[1];
                    let val = bytes[2];
                    if cc == 0x00 {
                        println!(
                            "SEND: Bank MSB - Channel {} Value {} [{}]",
                            channel, val, hex_string
                        );
                    } else if cc == 0x20 {
                        println!(
                            "SEND: Bank LSB - Channel {} Value {} [{}]",
                            channel, val, hex_string
                        );
                    } else {
                        println!(
                            "SEND: Control Change - Channel {} CC {} Value {} [{}]",
                            channel, cc, val, hex_string
                        );
                    }
                }
            }
            _ => {
                println!("SEND: [{}]", hex_string);
            }
        }
    } else {
        println!("SEND: [{}]", hex_string);
    }

    if let Err(e) = connection.send(bytes) {
        eprintln!("Error sending MIDI: {}", e);
    }
}

fn parse_u8(s: &str) -> Option<u8> {
    s.parse::<u8>().ok()
}

fn parse_hex_u8(s: &str) -> Option<u8> {
    if let Some(hex) = s.strip_prefix("0x") {
        u8::from_str_radix(hex, 16).ok()
    } else if let Some(hex) = s.strip_prefix("0X") {
        u8::from_str_radix(hex, 16).ok()
    } else {
        s.parse::<u8>().ok()
    }
}
