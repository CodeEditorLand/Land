//! # CLI::Run::Action::Boundary_Show: the `Boundary_Show` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Boundary_Show` verb handler; reads
//!   the argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

/// Print boundary rows (`store boundary <store> [filter]`): the service key
/// with its schema, channel and proxy counts, its holes and its schema ids.
pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Path = std::path::Path::new(&Arguments[1]);

	let Filter = Arguments.get(2).map(|Each| Each.as_str());

	let Rows = S!(Take_Ok(
		crate::Interface::Boundary::Read(Path),

		Rows,

		Why,

		Compositional::Fatal!("store: {Why}", 1)
	));

	let Shown:Vec<&crate::Interface::Boundary::Type> = Rows
		.iter()
		.filter(|Each| {
			match Filter {
				Some("noschema") => Each.Schemas.is_empty(),

				Some("channels") => !Each.Channels.is_empty(),

				Some(Needle) => Each.Service.contains(Needle),

				None => true,
			}
		})
		.collect();

	let With_Schemas =
		Shown.iter().filter(|Each| !Each.Schemas.is_empty()).count();

	let With_Channels =
		Shown.iter().filter(|Each| !Each.Channels.is_empty()).count();

	println!(
		"{} boundary(ies), {} with schemas, {} with channels",

		Shown.len(),

		With_Schemas,

		With_Channels
	);

	for Each in Shown.iter().take(20) {
		println!(
			"  {:<64} schemas={} channels={} proxies={} holes={}",

			Each.Service,

			Each.Schemas.len(),

			Each.Channels.len(),

			Each.Proxies.len(),

			Each.Holes
		);

		for ID in Each.Schemas.iter().take(6) {
			println!("    schema {ID}");
		}
	}
}
