//! # Hosted::CLI_Root: the shared clap root parser scaffold
//!
//! ## Contract
//!
//! - `CLI_Root!{ Struct, name, version, about, verb }` and
//!   `CLI_Root!{ Struct, author, name, version, about, verb }`: expand the
//!   clap `Parser` root struct `Struct` with the program `name`, `about` text,
//!   the CLI module's `version` constant and one optional `Verb` subcommand of
//!   the named verb enum type; the `author` form keeps clap's `author`
//!   attribute.
//! - `MUST` resolve `Parser` from `clap` at the call site (mechanism: the
//!   caller imports `clap::Parser`); the macro owns only the derive, the
//!   `#[command(...)]` metadata and the optional subcommand carrier.
//! - `MUST` preserve the clap metadata exactly: program name, `about` text,
//!   version constant, optional `author` and the optional subcommand field
//!   (mechanism: one `#[command(...)]` attribute per arm).
//! - `MUST` keep the verb enum local: the caller passes its own verb type so
//!   `CLI::Verb` stays the single verb set owner.
//!
//! ## Limits
//!
//! - Does not define any verb or flag; `CLI::Verb` owns the command surface.
//! - Does not alias `Struct`; a caller that exports `CLI::Root::Struct` adds
//!   the alias beside the invocation.
//!
//! Because: every CLI root parser repeated the same derive/command/struct
//! scaffold around one optional verb.

/// Expands the standard clap root parser for one CLI module.
#[macro_export]
macro_rules! CLI_Root {
	(
		$Struct:ident,
		name = $Name:literal,
		version = $Version:path,
		about = $About:literal,
		verb = $Verb:ty $(,)?
	) => {
		/// The root parser: the program name and its one optional verb.
		#[derive(Parser, Debug, Clone)]
		#[command(
			name = $Name,
			version = $Version,
			about = $About
		)]
		pub struct $Struct {
			/// The verb to run, or none when the binary was started bare.
			#[command(subcommand)]
			pub Verb: Option<$Verb>,
		}
	};

	(
		$Struct:ident,
		author,
		name = $Name:literal,
		version = $Version:path,
		about = $About:literal,
		verb = $Verb:ty $(,)?
	) => {
		/// The root parser: the program name and its one optional verb.
		#[derive(Parser, Debug, Clone)]
		#[command(
			name = $Name,
			author,
			version = $Version,
			about = $About
		)]
		pub struct $Struct {
			/// The verb to run, or none when the binary was started bare.
			#[command(subcommand)]
			pub Verb: Option<$Verb>,
		}
	};
}
