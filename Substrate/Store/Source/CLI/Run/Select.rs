//! # CLI::Run::Select: the `Select` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Select` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	// Store select <store> <composition>
	if Arguments.len() < 3 {
		super::Usage::Fn();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	let Compositions = S!(crate::Composition::Read(Store) |> Default);

	if !Compositions.iter().any(|Each| Each.ID == Arguments[2]) {
		eprintln!("store: composition `{}` is absent", Arguments[2]);

		std::process::exit(1);
	}

	let mut Rows = S!(crate::Selection::Read(Store) |> Default);

	if Rows.is_empty() {
		Rows = crate::Selection::Defaults();
	}

	for Each in Rows.iter_mut() {
		if Each.ID == "Active" {
			Each.Composition = Arguments[2].clone();
		}
	}

	if let Err(Why) = crate::Selection::Write(Store, &Rows) {
		Compositional::Fatal!("store: {Why}", 1);
	}

	let Capabilities = S!(crate::Capability::Read(Store) |> Default);

	let Routes = S!(crate::Route::Read(Store) |> Default);

	let Existing = S!(crate::Rail::Read(Store) |> Default);

	let (Rails, Touches) = match crate::Rail::Reduce(
		&Capabilities,

		&Compositions,

		&Routes,

		&Arguments[2],

		&Existing,
	) {
		Ok(Each) => Each,

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	};

	let _ = crate::Rail::Write(Store, &Rails);

	let _ = crate::Rail::Write_Touches(Store, &Touches);

	println!(
		"select	{} \\ {} rail(s), {} touch(es)",

		Arguments[2],

		Rails.len(),

		Touches.len()
	);
}
