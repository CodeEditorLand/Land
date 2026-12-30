//! # CLI::Run::Inspect::Schema_Show: the `Schema_Show` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Schema_Show` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

/// Print schema rows (`store schema <store> [filter]`): kind, module:line,
/// extends, members (kind name signature) and hole count.
pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Path = std::path::Path::new(&Arguments[1]);

	let Filter = Arguments.get(2).map(|Each| Each.as_str());

	let Rows = S!(Take_Ok(
		crate::Contract::Schema::Read(Path),

		Rows,

		Why,

		Compositional::Fatal!("store: {Why}", 1)
	));

	let Shown:Vec<&crate::Contract::Schema::Type> = Rows
		.iter()
		.filter(|Each| {
			match Filter {
				Some(Needle) => {
					Each.Name.contains(Needle) || Each.ID.contains(Needle)
				},

				None => true,
			}
		})
		.collect();

	println!("{} schema(s)", Shown.len());

	for Each in Shown.iter().take(12) {
		println!(
			"  {} {} {}:{} members={} holes={} extends={:?}",

			Each.Kind,

			Each.Name,

			Each.Module,

			S!(Each.Line.map(|L| L.to_string()) |> Default),

			Each.Members.len(),

			Each.Holes.len(),

			Each.Extends
		);

		for Member in Each.Members.iter().take(30) {
			println!(
				"    {:<9} {:<24} {}",

				Member.Kind, Member.Name, Member.Signature
			);
		}
	}
}
