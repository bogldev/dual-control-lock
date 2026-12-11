//! Project tasks, run with `cargo xtask <task>` (the alias is in .cargo/config.toml).
//!
//! `cargo xtask evidence` (section "The evidence tool") reads docs/requirements.md, finds the
//! `/// verifies:` tags, runs the tests and writes the traceability matrix to evidence/.

use std::process;

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("evidence") => {
            eprintln!("cargo xtask evidence: not written yet");
            process::exit(1);
        }
        _ => {
            eprintln!("usage: cargo xtask evidence");
            process::exit(2);
        }
    }
}
