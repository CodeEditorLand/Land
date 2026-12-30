//! # CLI::Run::Action::Check: the `Check` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Check` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	// Store check <store>
	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Diagnostics = S!(Take_Ok(
		crate::Build::Check::Run::Fn(std::path::Path::new(&Arguments[1])),

		Each,

		Why,

		{
			Compositional::Fatal!("store: {Why}", 1);
		}
	));

	// The gate's own answer: a check that found something exits non-zero, so a
	// script reads the same verdict the Console prints.
	for Each in &Diagnostics {
		println!(
			"{}\t{}\t{}\t{}",

			Each.Check, Each.Subject, Each.Severity, Each.Message
		);
	}

	println!("{} diagnostic(s)", Diagnostics.len());

	match Diagnostics.is_empty() {
		true => {},

		false => std::process::exit(1),
	}
}
