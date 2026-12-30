//! # CLI::Run::Inspect::Steps: the `Steps` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Steps` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

/// List the procedure steps (`store steps <store> [procedure]`).
pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Path = std::path::Path::new(&Arguments[1]);

	let Filter = Arguments.get(2).map(|Each| Each.as_str());

	let Rows = S!(Take_Ok(
		crate::Workflow::Step::Read(Path),

		Rows,

		Why,

		Compositional::Fatal!("store: {Why}", 1)
	));

	let Shown:Vec<&crate::Workflow::Step::Type> = Rows
		.iter()
		.filter(|Each| {
			match Filter {
				Some(Prefix) => {
					Each.Procedure == Prefix || Each.ID.starts_with(Prefix)
				},

				None => true,
			}
		})
		.collect();

	println!("{} step(s)", Shown.len());

	for Each in Shown.iter() {
		println!(
			"  {:<34} {:<20} {:<14} {:<9} {:<22} {:<30} {}",

			Each.ID,

			Each.Procedure,

			Each.Profile,

			Each.Outcome,

			Each.Command,

			Each.Gate,

			Each.Digest.chars().take(12).collect::<String>()
		);
	}
}
