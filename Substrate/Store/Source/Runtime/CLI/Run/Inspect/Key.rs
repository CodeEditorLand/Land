//! # CLI::Run::Inspect::Key: the `Key` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Key` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Rows = S!(Take_Ok(
		crate::Inventory::Key::Read(std::path::Path::new(&Arguments[1])),

		Each,

		Why,

		{
			Compositional::Fatal!("store: {Why}", 1);
		}
	));

	let Filter =
		S!(Arguments.get(2).map(|Each| Each.to_lowercase()) |> Default);

	let Hits:Vec<_> = Rows
		.iter()
		.filter(|Each| {
			Filter.is_empty() || Each.Family.to_lowercase() == Filter
		})
		.collect();

	println!("{} key(s)", Hits.len());

	for Each in Hits.iter().take(200) {
		println!("  {:<14} {:<44} {}", Each.Family, Each.ID, Each.Source);
	}
}
