//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `BundleVerb`: the closed set of Bundle verbs, one variant per command
//!   spelling (`Write`).
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   and every long flag with `#[arg(long = "...")]` (mechanism: explicit
//!   attributes; no `rename_all`).
//! - `MUST` match this enum exhaustively in `CLI::Run::Fn` (mechanism: `match`
//!   without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Fn` matches this enum
//!   and the `Write` helper owns the work.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

/// The Bundle verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum BundleVerb {
	/// Scan a compiled viewer for its assets and write the bundle
	#[command(name = "Write")]
	Write {
		/// The compiled ConsoleViewer binary to scan
		#[arg(long = "Binary", alias = "binary")]
		Binary: PathBuf,

		/// The directory the asset bundle is written into
		#[arg(long = "Assets", alias = "assets")]
		Assets: PathBuf,
	},
}

use std::path::PathBuf;

use clap::Subcommand;
