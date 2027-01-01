//! # CLI::Root: the parser that owns the verb
//!
//! ## Contract
//!
//! - `ViewerRoot`: the clap root parser named `ConsoleViewer` with one optional
//!   `CLI::Verb::ViewerVerb` subcommand.
//! - `MUST` an absent verb yield `None`; `CLI::Run::Fn` dispatches the declared
//!   default `Serve` verb for it (mechanism: `Option` field).
//! - Refuses a global flag table: the parser has no flag fields; flags belong
//!   to the verb that reads them (mechanism: struct shape).
//!
//! ## Limits
//!
//! - Does not validate or dispatch the verb; `CLI::Run::Fn` owns dispatch.
//! - Nothing at this level: declaration file.
//!
//! Because: clap derives a parser from a struct while the verbs are an enum;
//! this struct is the single carrier of that enum.

/// The root parser: the program name and its one optional verb.
#[derive(Parser, Debug, Clone)]
#[command(
	name = "ConsoleViewer",
	version = crate::CLI::Version::Identity,
	about = "ConsoleViewer: live web view of the Console telemetry pipe"
)]
pub struct ViewerRoot {
	/// The verb to run, or none when the binary was started bare.
	#[command(subcommand)]
	pub Verb: Option<crate::CLI::Verb::Enum>,
}

use clap::Parser;
