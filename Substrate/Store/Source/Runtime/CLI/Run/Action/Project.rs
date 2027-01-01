//! # CLI::Run::Action::Project: the `Project` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Project` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments: &[String]) {
	// Store project <store> <element> <dir>
	if Arguments.len() < 4 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	let Dir = std::path::Path::new(&Arguments[3]);

	match crate::Build::Projector::Fn(Store, &Arguments[2], Dir) {
		Ok(Files) => {
			for At in Files {
				println!("project\tprojected {}", At.display());
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
