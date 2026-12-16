//! # Factory expand: expand every authored `.factory.rs` file under a root
//!
//! ## What this is
//!
//! A small command-line face over `Factory::Tree`: `--Path`, `--Check`,
//! `--Adopt`, `--Verbose`.
//!
//! ## Why it exists
//!
//! The migration needs a tool that builds before the tree it rewrites does;
//! `Maintain Expand` calls the same library afterwards.
//!
//! ## What it refuses
//!
//! - An unknown flag: named with the accepted set.
//! - A failed walk or expansion: printed and exits non-zero.

use std::path::PathBuf;

use Factory::Tree;

fn main() {
	let mut Path = PathBuf::from(".");

	let mut Options = Tree::Options::default();

	let mut Verbose = false;

	let mut Arguments = std::env::args().skip(1);

	while let Some(Argument) = Arguments.next() {
		match Argument.as_str() {
			"--Path" => {
				Path = PathBuf::from(Arguments.next().unwrap_or_default());
			},

			"--Check" => Options.Check = true,

			"--Adopt" => Options.Adopt = true,

			"--Verbose" => Verbose = true,

			Other => {
				eprintln!("unknown argument `{Other}`; accepted: --Path, --Check, --Adopt, --Verbose");

				std::process::exit(2);
			},
		}
	}

	match Tree::Fn(&Path, Options) {
		Ok(Summary) => {
			if Verbose || Options.Check || Options.Adopt {
				println!(
					"Expand: {} authored, {} generated changed, {} adopted{}",
					Summary.Authored,
					Summary.Changed,
					Summary.Adopted,
					match Options.Check { true => " [check]", false => "" }
				);
			}
		},

		Err(Why) => {
			eprintln!("{Why}");

			std::process::exit(1);
		},
	}
}
