//! # Hosted::CLI_Main: the shared CLI entry point
//!
//! ## Contract
//!
//! - `CLI_Main!(CLI)`: expands `fn main()` that parses `CLI::Root::Struct` via
//!   `clap::Parser`, calls `CLI::Run::Fn(Parsed.Verb)`, and prints `Error:
//!   {cause}` to stderr then exits 1 on `Err`.
//! - `MUST` resolve `clap` at the call site (mechanism: `::clap::Parser` in the
//!   expansion; the caller depends on `clap`).
//! - `MUST` take the CLI module name as an identifier so `CLI::Root` and
//!   `CLI::Run` resolve to the caller's module.
//!
//! ## Limits
//!
//! - Does not own the CLI grammar; `CLI::Root` and `CLI::Run` own it.
//!
//! Because: nine binary entry points repeated the same parse/run/exit block.

/// Expands the standard CLI `main` for the named `CLI` module.
#[macro_export]
macro_rules! CLI_Main {
	($CLI:ident) => {
		fn main() {
			let Parsed = <$CLI::Root::Struct as ::clap::Parser>::parse();

			match $CLI::Run::Fn(Parsed.Verb) {
				Ok(()) => {},

				Err(Cause) => {
					eprintln!("Error: {}", Cause);

					std::process::exit(1);
				},
			}
		}
	};
}
