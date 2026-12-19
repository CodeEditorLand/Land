//! # Bundle: write the asset bundle a compiled viewer asks for
//!
//! ## What this is
//!
//! The one build step the viewer cannot do for itself: read a compiled
//! `ConsoleViewer` binary, scan it for the assets it was built with, and write
//! the `assets` directory `AssetBundle::load` reads beside it.
//!
//! ## Why it exists
//!
//! The manifest is keyed by content hashes that are baked into the binary at
//! compile time, so a bundle made from any other build cannot answer this one -
//! the viewer starts, then panics resolving an asset id the catalog does not
//! hold. The bundler that writes it ships as a library behind `topcoat-asset`'s
//! `bundler` feature and has no command of its own, so this binary is the
//! command: `Bundle <binary> <assets dir>`.
//!
//! The image build runs it between compiling the viewer and copying the result
//! into the runtime stage, which is why it lives in this crate rather than
//! outside it.
//!
//! ## What it refuses
//!
//! - A default cache location: the bundler's own fallback panics when the
//!   platform cache directory is absent, so the cache is placed beside the
//!   bundle where the build can see and discard it.
//! - A silent failure: a missing binary or a failed bundle exits non-zero with
//!   the cause on standard error.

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
