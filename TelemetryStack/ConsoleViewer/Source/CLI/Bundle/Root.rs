//! # CLI::Root: the parser that owns the verb
//!
//! ## Contract
//!
//! - `BundleRoot`: the clap root parser named `Bundle` with one optional
//!   `CLI::Verb::BundleVerb` subcommand.
//! - `MUST` an absent verb yield `None`; `CLI::Run::Fn` refuses it because
//!   `Write` requires `--Binary` and `--Assets` (mechanism: `Option` field).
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
	name = "Bundle",
	version = crate::CLI::Version::Identity,
	about = "Bundle: write the asset bundle a compiled viewer asks for"
)]
pub struct BundleRoot {
	/// The verb to run, or none when the binary was started bare.
	#[command(subcommand)]
	pub Verb: Option<crate::CLI::Verb::Enum>,
}

use clap::Parser;
