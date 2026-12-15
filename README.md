# Dual-Control Lock Controller

The controller of an electronic vault lock that takes two people to open, written in Rust and
verified against a 23-requirement specification.

## Run it

You need Rust 1.85 or newer.

```sh
git clone https://github.com/bogldev/dual-control-lock.git
cd dual-control-lock
cargo build --release
./target/release/dual-control-lock events.txt
```

`events.txt` is a script of timed events (times in milliseconds):

```
USER alice 0471
USER bob 82713390
SUPERVISOR 5512
1000 PIN alice 0471
4200 PIN bob 82713390
14200 TICK
14390 BOLT RETRACTED
20100 DOOR OPEN
95000 DOOR CLOSED
100000 TICK
100150 BOLT EXTENDED
```

The program prints every command and state change:

```
0 CMD EXTEND_BOLT
0 STATE LOCKED
1000 STATE AWAITING_SECOND
4200 STATE TIME_DELAY
14200 CMD RETRACT_BOLT
14200 STATE UNLOCKED
20100 STATE DOOR_OPEN
95000 STATE RELOCKING
100000 CMD EXTEND_BOLT
100000 STATE LOCKED
```

## Features

- **Dual authorization:** two different users must enter valid PINs within 60 seconds.
- **Time delay:** the bolt retracts 10 seconds after the second PIN. CANCEL stops it.
- **Relock:** the bolt extends if the door isn't opened within 30 seconds, or 5 seconds after it
  closes.
- **Lockout:** three invalid PINs in a row disable the keypad for 5 minutes.
- **Tamper lockdown:** a tamper signal or a forced door extends the bolt and sounds the alarm until
  a supervisor resets it.
- **Fail-secure faults:** if the bolt sensor disagrees with the command for 500 ms, the bolt is
  commanded extended and the alarm sounds.
- **Script checking:** a malformed script is rejected with its line number and exit code 2.

The rules live in `core/`, a `no_std` state machine with no I/O and no clock. The caller passes in
the time, so every run is repeatable.

## Tests and evidence

```sh
cargo test --workspace
cargo xtask evidence
```

- [docs/requirements.md](docs/requirements.md) lists every requirement and how it is verified.
- Tests are tagged with the requirements they verify, including boundary cases such as 59,999 and
  60,000 ms.
- `cargo xtask evidence` runs the tests and writes a traceability matrix to `evidence/rtm.md` and
  `evidence/rtm.json`. It exits with an error if a tagged test fails or a tag names an unknown
  requirement.

The specification comes from a structured practice project.
