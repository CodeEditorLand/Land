//! # CLI::Run::Table::Plan: the `Plan` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Plan` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	// Store plan <store> <id> <file> <revision> [derivation]
	if Arguments.len() < 5 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Derivation =
		Arguments.get(5).map(|Each| Each.as_str()).unwrap_or("ingest");

	match crate::Build::Plan::Ingest(
		std::path::Path::new(&Arguments[1]),

		&Arguments[2],

		std::path::Path::new(&Arguments[3]),

		&Arguments[4],

		Derivation,
	) {
		Ok(Count) => println!("plan\t{Count} record(s) written"),

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
