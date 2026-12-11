//! The driver: reads the event script, feeds each event to the controller in lock-core, and
//! prints what the controller decides.
//!
//! Usage: dual-control-lock [--audit <file>] <script>

use std::{env, fs, process};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(path) = args.last() else {
        eprintln!("usage: dual-control-lock [--audit <file>] <script>");
        process::exit(2);
    };
    let script = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("error: cannot read {path}: {e}");
            process::exit(2);
        }
    };

    // Debug output on stderr is safe: the tester only reads stdout lines like "0 STATE LOCKED".
    eprintln!("read {} lines from {path}", script.lines().count());

    // Section 1: power up. Ask lock-core what happens at time 0 and print it:
    //
    //   0 CMD EXTEND_BOLT
    //   0 STATE LOCKED
}
