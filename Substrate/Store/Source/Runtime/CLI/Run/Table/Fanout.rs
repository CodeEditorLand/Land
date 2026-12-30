//! # CLI::Run::Table::Fanout: the `Fanout` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Fanout` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	let Plan = super::super::super::Lifecycle::Unwrap::Fn(
		crate::Flow::Fanout::Last::Fn(
			super::super::super::Lifecycle::Store_Path::Fn(Arguments),
		),
	);

	println!(
		"fanout	tables: {}\nfanout	views: {}\nfanout	hooks: {}",

		Plan.Table.join(", "),

		Plan.Views.join(", "),

		Plan.Hooks.join(", ")
	);
}
