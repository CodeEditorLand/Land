//! # CLI::Run::Lifecycle::Migrate: the `Migrate` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Migrate` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 5 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Applied = super::super::super::Lifecycle::Unwrap::Fn(
		crate::Build::Migration::Apply::Fn(
			super::super::super::Lifecycle::Store_Path::Fn(Arguments),

			&Arguments[2],

			&Arguments[3],

			&Arguments[4],
		),
	);

	println!(
		"migrate	{} {} -> {} ({})",

		Arguments[2],

		if Applied { "applied" } else { "no-op" },

		Arguments[3],

		Arguments[4]
	);
}
