# Dual-control lock controller

The controller of an electronic vault lock that takes two people to open, written in Rust and
verified against a numbered specification.

```
Cargo.toml          the dual-control-lock binary (the driver) + the workspace
src/main.rs         reads an event script, feeds the controller, prints commands and states
core/               lock-core: the controller (no_std)
xtask/              cargo xtask evidence: the traceability matrix
docs/               requirements.md (from section 8)
```

```sh
cargo build --release
./target/release/dual-control-lock events.txt
cargo test --workspace
cargo xtask evidence
```
