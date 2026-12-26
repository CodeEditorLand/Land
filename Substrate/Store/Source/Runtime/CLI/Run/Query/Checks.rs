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

	match crate::Build::Check::Write(
		std::path::Path::new(&Arguments[1]),

		&crate::Build::Check::Defaults(),
	) {
		Ok(Count) => {
			let Terminals = crate::Lifecycle::Terminal::Write(
				std::path::Path::new(&Arguments[1]),

				&crate::Lifecycle::Terminal::Defaults(),
			)
			.unwrap_or(0);

			let Connections = crate::Flow::Connection::Write(
				std::path::Path::new(&Arguments[1]),

				&crate::Flow::Connection::Defaults(),
			)
			.unwrap_or(0);

			let _ = crate::Flow::Reducer::Run(
				std::path::Path::new(&Arguments[1]),

				"Connection::Derive",
			);

			for Derive in [
				"View::Derive",

				"Column::Derive",

				"Index::Derive",

				"Listener::Derive",
			] {
				let _ = crate::Flow::Reducer::Run(
					std::path::Path::new(&Arguments[1]),

					Derive,
				);
			}

			let Keys = crate::Flow::Reducer::Run(
				std::path::Path::new(&Arguments[1]),

				"Key::Collect",
			)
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
