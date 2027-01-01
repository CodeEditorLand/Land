//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `ViewerVerb`: the closed set of ConsoleViewer verbs, one variant per command
//!   spelling (`Serve`).
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   (mechanism: explicit attributes; no `rename_all`).
//! - `MUST` match this enum exhaustively in `CLI::Run::Fn` (mechanism: `match`
//!   without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Fn` matches this enum
//!   and the server start lives in `Main`.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

/// The ConsoleViewer verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum ViewerVerb {

	/// Start the live telemetry view
	#[command(name = "Serve")]
	Serve,
}

use clap::Subcommand;
