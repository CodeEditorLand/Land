//! # CLI::Run::Query::Checks: the `Checks` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Checks` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	match crate::Build::Check::Write(Store, &crate::Build::Check::Defaults()) {
		Ok(Count) => {
			let Terminals = match crate::Lifecycle::Terminal::Write(
				Store,

				&crate::Lifecycle::Terminal::Defaults(),
			) {
				Ok(Written) => Written,

				Err(Why) => {
					eprintln!("checks	Terminal	refused: {Why}");

					0
				},
			};

			let Connections = match crate::Flow::Connection::Write(
				Store,

				&crate::Flow::Connection::Defaults(),
			) {
				Ok(Written) => Written,

				Err(Why) => {
					eprintln!("checks	Connection	refused: {Why}");

					0
				},
			};

			// Every derivation the verb runs reports its refusal by name
			// instead of silently leaving the derived tables incomplete.
			for Derive in [
				"Connection::Derive",

				"View::Derive",

				"Column::Derive",

				"Index::Derive",

				"Listener::Derive",
			] {
				if let Err(Why) = crate::Flow::Reducer::Run(Store, Derive) {
					eprintln!("checks	{Derive}	refused: {Why}");
				}
			}

			let Keys = crate::Flow::Reducer::Run(Store, "Key::Collect")
				.unwrap_or_else(|Why| Why);

			println!(
				"checks	{Count} check(s) written; {Terminals} terminal(s) \
				 written; {Connections} connection(s) written; {Keys}"
			);
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
