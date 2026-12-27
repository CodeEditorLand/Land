//! # Hosted::CLI_Main: the shared CLI entry point
//!
//! ## Contract
//!
//! - `CLI_Main!(CLI)`: expands `fn main()` that parses `CLI::Root::Struct` via
//!   `clap::Parser`, calls `CLI::Run::Fn(Parsed.Verb)`, and prints `Error:
//!   {cause}` to stderr best-effort then exits 1 on `Err`.
//! - `MUST` ignore a closed or broken stderr pipe (mechanism:
//!   `$crate::Stdio::Stderr::Fn`), so a launcher that closed the inherited
//!   handles cannot abort the CLI while it reports its failure.
//! - `MUST` run parsing and dispatch on a worker thread with a 32 MiB stack:
//!   Windows debug binaries get a 1 MiB main-thread stack, which the CLI's
//!   large clap/dispatch frames exhaust before any verb can run.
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
			let Worker = std::thread::Builder::new()
				.name(String::from("cli-main"))
				.stack_size(32 * 1024 * 1024)
				.spawn(|| {
					let Parsed =
						<$CLI::Root::Struct as ::clap::Parser>::parse();

					match $CLI::Run::Fn(Parsed.Verb) {
						Ok(()) => {},

						Err(Cause) => {
							let _ = $crate::Stdio::Stderr::Fn(
								::std::format_args!(
									"Error: {}\n",
									Cause
								),
							);

							std::process::exit(1);
						},
					}
				});

			match Worker {
				Ok(Handle) => {
					if let Err(Panic) = Handle.join() {
						std::panic::resume_unwind(Panic);
					}
				},

				Err(Cause) => {
					let _ = $crate::Stdio::Stderr::Fn(
						::std::format_args!(
							"Error: failed to start CLI thread: {}\n",
							Cause
						),
					);

					std::process::exit(1);
				},
			}
		}
	};
}
