//! lock-core: the dual-control lock controller. The rules, and nothing else.
//!
//! No files, no printing, no clock. The driver (src/main.rs) hands in each event with its time
//! and prints what the controller decides. That keeps the rules easy to test, and lets this crate
//! build for a microcontroller (the last section).

// std for your unit tests; only core and alloc in the real build.
#![cfg_attr(not(test), no_std)]

extern crate alloc;

// The design is yours. One way to start:
//
//   pub enum State { Locked, AwaitingSecond, TimeDelay, Unlocked, ... }
//   pub enum Command { ExtendBolt, RetractBolt, AlarmOn, AlarmOff }
//   pub enum Output { Command(Command), State(State) }
//
//   pub struct Controller { ... }
//
//   impl Controller {
//       pub fn power_up(&mut self) -> Vec<Output>                    // what happens at time 0
//       pub fn handle(&mut self, now_ms: u64, event: Event) -> Vec<Output>
//   }
