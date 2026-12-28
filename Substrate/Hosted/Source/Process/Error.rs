//! # Hosted::Process::Error: why the runner could not produce an outcome
//!
//! ## Contract
//!
//! - `Spawn { Program, Message }`: the child could not be started (missing
//!   executable, refused permissions, invalid working directory).
//! - `Wait { Message }`: the operating system refused to report the child's
//!   exit status.
//! - `Runtime { Message }`: the blocking form could not create its private
//!   runtime or worker thread, or the worker panicked.
//! - `Display` renders the program and message for caller error chains.
//!
//! ## Limits
//!
//! - A non-zero exit, a timeout and a cancellation are `Outcome` values, not
//!   errors.

use std::fmt;

/// Runner failure that prevented a structured outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {

	/// The child could not be spawned.
	Spawn {
		/// Program text as requested.
		Program:String,

		/// Operating-system error text.
		Message:String,
	},

	/// The child could not be waited for.
	Wait {
		/// Operating-system error text.
		Message:String,
	},

	/// The blocking worker runtime could not be created or did not return.
	Runtime {
		/// Setup or worker failure text.
		Message:String,
	},
}

impl fmt::Display for Error {

	fn fmt(&self, Formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Spawn { Program, Message } => {
				write!(Formatter, "spawn {Program}: {Message}")
			},

			Self::Wait { Message } => {
				write!(Formatter, "wait for child: {Message}")
			},

			Self::Runtime { Message } => {
				write!(Formatter, "blocking process runtime: {Message}")
			},
		}
	}
}

impl std::error::Error for Error {}
