//! # CLI::Run::Lifecycle::Land: the `Land` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Land` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	// Store land <store> <root> <path> <before> <predicate> <gate> <verdict>
	// <at>
	if Arguments.len() < 9 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	match crate::Knowledge::Change::Landed::Fn(
		std::path::Path::new(&Arguments[1]),

		std::path::Path::new(&Arguments[2]),

		&Arguments[3],

		&Arguments[4],

		&Arguments[5],

		&Arguments[6],

		&Arguments[7],

		&Arguments[8],
	) {
		Ok(Count) => println!("land\t{Count} change record(s) written"),

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
