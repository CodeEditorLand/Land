//! # Hosted::Process::Stdin::Stdin: input attached to the child
//!
//! ## Contract
//!
//! - `Null`: the child reads end-of-file from a null device.
//! - `Inherit`: the child shares the parent's standard input.
//! - `Bytes(Bytes)`: the runner pipes stdin, writes `Bytes` from an owned
//!   writer task and then closes the pipe so the child sees end-of-input. A
//!   write failure is recorded as `Outcome::InputError` instead of failing the
//!   whole run.
//! - `Piped`: the runner pipes stdin and keeps the write end open (nothing is
//!   written) until the run settles or its future is dropped, matching a
//!   long-lived sidecar spawned with a piped but idle standard input.
//!
//! ## Limits
//!
//! - Input is written once, in order, and then closed, or held open without
//!   writing for `Piped`; interactive duplex protocols stay with the caller
//!   that owns both ends of the conversation.
//! - Writing is concurrent with stdout/stderr draining, so a child may write
//!   output before it has consumed all input without deadlocking the runner.

/// Standard input mode for a child command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stdin {
	/// A null device (immediate end-of-file).
	Null,

	/// The parent's standard input.
	Inherit,

	/// Bytes written to a piped stdin, then end-of-input.
	Bytes(Vec<u8>),

	/// A piped stdin kept open without writing until the run ends.
	Piped,
}
