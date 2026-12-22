//! # CLI::Run::Rails: the `Rails` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Rails` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::Usage::Fn();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	let Active = match crate::Selection::Active(Store) {
		Ok(Each) => Each.Composition,

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	};

	let Capabilities = S!(crate::Capability::Read(Store) |> Default);

	let Compositions = S!(crate::Composition::Read(Store) |> Default);

	let Routes = S!(crate::Route::Read(Store) |> Default);

	let Existing = S!(crate::Rail::Read(Store) |> Default);

	let (Rows, Touches) = match crate::Rail::Reduce(
		&Capabilities,

		&Compositions,

		&Routes,

		&Active,

		&Existing,
	) {
		Ok(Each) => Each,

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	};

	if let Err(Why) = crate::Rail::Write(Store, &Rows) {
		Compositional::Fatal!("store: {Why}", 1);
	}

	if let Err(Why) = crate::Rail::Write_Touches(Store, &Touches) {
		Compositional::Fatal!("store: {Why}", 1);
	}

	println!(
		"rails\t{} rail(s), {} touch(es) for {}",

		Rows.len(),

		Touches.len(),

		Active
	);
}
