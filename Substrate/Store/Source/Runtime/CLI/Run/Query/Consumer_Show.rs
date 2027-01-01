//! # CLI::Run::Query::Consumer_Show: the `Consumer_Show` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Consumer_Show` verb handler; reads
//!   the argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

/// Print the consumer rows of one service row key (`store consumer <store>
/// <service>`).
pub fn Fn(Arguments: &[String]) {
	if Arguments.len() < 3 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Key = &Arguments[2];

	match crate::Projection::Consumer::Read(std::path::Path::new(&Arguments[1]))
	{
		Ok(Rows) => {
			let Owned: Vec<&crate::Projection::Consumer::Type> =
				Rows.iter().filter(|Each| &Each.Service == Key).collect();

			println!("{} consumer(s) of {Key}", Owned.len());

			for Row in Owned {
				println!("  {:<12} {}", Row.Context, Row.Module);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
