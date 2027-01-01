//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<(), String>`: dispatch each parsed verb
//!   to the action it names; `None` dispatches the declared default `Serve`
//!   verb. Both return `Ok(())` so `Main` starts the server.
//! - `MUST` cover every `CLI::Verb::ViewerVerb` variant with a named arm (mechanism:
//!   exhaustive `match`).
//!
//! ## Limits
//!
//! - Does not start the server; `Main` owns the Topcoat start-up.
//!
//! Because: an exhaustive `match` over `CLI::Verb::ViewerVerb` means a new verb
//! cannot be parsed and then silently ignored.

/// Dispatch one parsed verb to the action it names.
///
/// # Errors
///
/// Never returns an error today; the signature keeps the dispatcher shape.
pub fn Fn(Verb:Option<Enum>) -> Result<(), String> {

	match Verb {
		None | Some(Enum::Serve) => Ok(()),
	}
}

use crate::CLI::Verb::Enum;
