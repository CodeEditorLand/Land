//! # CLI::Run::Migrate: the `Migrate` verb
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
		super::Usage::Fn();
	}

	let Applied = super::Unwrap::Fn(crate::Migration::Apply(
		super::Store_Path::Fn(Arguments),

		&Arguments[2],

		&Arguments[3],

		&Arguments[4],
	));

	println!(
		"migrate	{} {} -> {} ({})",

		Arguments[2],

		if Applied { "applied" } else { "no-op" },

		Arguments[3],

		Arguments[4]
	);
}
