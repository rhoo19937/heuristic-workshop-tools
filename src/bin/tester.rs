use oil_king_tools::{parse_input, State, PERIOD};
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: tester <command> [<args>...]");
        std::process::exit(1);
    }
    let mut input_text = String::new();
    std::io::stdin().read_to_string(&mut input_text).unwrap();
    let input = parse_input(&input_text).unwrap_or_else(|e| { eprintln!("Invalid input: {}", e); std::process::exit(1) });
    let mut child = Command::new(&args[0]).args(&args[1..]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn().unwrap_or_else(|e| { eprintln!("failed to execute {}: {}", args[0], e); std::process::exit(1) });
    let mut child_in = child.stdin.take().unwrap();
    let mut child_out = BufReader::new(child.stdout.take().unwrap());
    let mut state = State::new(&input);
    for turn in 0..PERIOD {
        if let Err(e) = child_in.write_all(state.query().as_bytes()).and_then(|_| child_in.flush()) {
            eprintln!("Failed to send query at turn {}: {}", turn, e);
            let _ = child.kill();
            std::process::exit(1);
        }
        let mut line = String::new();
        match child_out.read_line(&mut line) {
            Ok(0) => { eprintln!("Unexpected EOF at turn {}", turn); let _ = child.kill(); std::process::exit(1); }
            Ok(_) => {}
            Err(e) => { eprintln!("Failed to read output at turn {}: {}", turn, e); let _ = child.kill(); std::process::exit(1); }
        }
        print!("{}", line);
        if let Err(e) = state.apply(&line, &input.events[turn]) {
            eprintln!("Invalid output at turn {}: {}", turn, e);
            let _ = child.kill();
            eprintln!("Score = 0");
            std::process::exit(1);
        }
    }
    drop(child_in);
    let status = child.wait().unwrap();
    if !status.success() { eprintln!("Solution exited with {}", status); std::process::exit(1); }
    eprintln!("Score = {}", state.score.max(1));
}
