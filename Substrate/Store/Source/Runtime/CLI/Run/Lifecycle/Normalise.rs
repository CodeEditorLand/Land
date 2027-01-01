//! # CLI::Run::Lifecycle::Normalise: the `Normalise` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Normalise` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	match crate::Knowledge::Change::Normalise::Fn(std::path::Path::new(
		&Arguments[1],
	)) {
		Ok(Count) => println!("normalise\t{Count} change record(s) rewritten"),

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
