//! # CLI::Run::Action::Verify: the `Verify` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Verify` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {
	// Store verify <store> <composition> <binary>
	if Arguments.len() < 4 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	match crate::Build::Verifier::Fn(
		Store,
		&Arguments[2],
		std::path::Path::new(&Arguments[3]),
	) {
		Ok((Clean, Text)) => {
			println!("{Text}");

			if !Clean {
				std::process::exit(1);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
