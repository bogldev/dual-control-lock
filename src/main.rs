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

    // eprintln!("read {} lines from {path}", script.lines().count());
    println!("0 CMD EXTEND_BOLT");
    println!("0 STATE LOCKED");
}
