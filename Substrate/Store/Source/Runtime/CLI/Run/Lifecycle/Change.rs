//! # CLI::Run::Lifecycle::Change: the `Change` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Change` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments: &[String]) {
	// Store change <store> <path> <before> <after> <predicate> <gate> <verdict>
	// <at>
	if Arguments.len() < 9 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let One = crate::Knowledge::Change::Type {
		After: Arguments[4].clone(),

		At: Arguments[8].clone(),

		Before: Arguments[3].clone(),

		Gate: Arguments[6].clone(),

		Path: Arguments[2].clone(),

		Predicate: Arguments[5].clone(),

		Verdict: Arguments[7].clone(),
	};

	match crate::Knowledge::Change::Write(
		std::path::Path::new(&Arguments[1]),
		&[One],
	) {
		Ok(Count) => println!("change\t{Count} record(s) written"),

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
