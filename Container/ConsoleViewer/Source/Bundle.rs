//! # Bundle: write the asset bundle a compiled viewer asks for
//!
//! ## Contract
//!
//! - `main()`: `Bundle <binary> <assets dir>` reads the compiled
//!   `ConsoleViewer` binary, scans it for the assets it was built with, and
//!   writes the `assets` directory `AssetBundle::load` reads beside it; the
//!   bundler cache is `<assets dir>/.cache`.
//! - `MUST` place the cache beside the bundle, not in the platform cache
//!   directory (mechanism: `BundlerConfig::cache_dir`).
//! - Refuses a wrong argument count with the usage line and exit 2 (mechanism:
//!   `match` on the argument slice).
//! - Refuses a missing binary or a failed bundle with the cause on standard
//!   error and exit 1 (mechanism: `Result` mapped to `process::exit`).
//!
//! ## Limits
//!
//! - The bundle is keyed by content hashes baked into that exact binary; a
//!   bundle made from any other build cannot serve it.
//!
//! Because: `topcoat-asset`'s bundler ships as a library with no command of
//! its own, and the manifest must match the binary's compile-time hashes.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{env, fs, path::PathBuf};

fn main() {
	let Arguments:Vec<String> = env::args().skip(1).collect();

	let (Binary, Out) = match Arguments.as_slice() {
		[Binary, Out] => (PathBuf::from(Binary), PathBuf::from(Out)),

		_ => {
			eprintln!("usage: Bundle <binary> <assets dir>");

			std::process::exit(2);
		},
	};

	let Bytes = match fs::read(&Binary) {
		Ok(Bytes) => Bytes,

		Err(Cause) => {
			eprintln!("Bundle: {}: {Cause}", Binary.display());

			std::process::exit(1);
		},
	};

	let Config =
		topcoat_asset::BundlerConfig::new().cache_dir(Out.join(".cache"));

	let Bundler = topcoat_asset::Bundler::new(&Config);

	match Bundler.bundle(&Bytes, &Out) {
		Ok(()) => {
			println!("Bundle: {} -> {}", Binary.display(), Out.display());
		},

		Err(Cause) => {
			eprintln!("Bundle: {Cause}");

			std::process::exit(1);
		},
	}
}
