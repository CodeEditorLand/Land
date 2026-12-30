//! # CLI::Run::Query::Composition: the `Composition` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Composition` verb handler; reads the
//!   argv-shaped `Arguments` (`<store> <id> <output path>`) built by
//!   `CLI::Run::Fn` and writes the emitted crate to the explicit output path.
//! - `MUST` require the explicit output path: the composition crate has no
//!   declared generated target, so there is no default destination.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	// Store composition <store> <id> <output path>
	if Arguments.len() < 4 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	let Compositions =
		S!(Take_Ok(crate::Contract::Composition::Read(Store), Each, Why, {
			Compositional::Fatal!("store: {Why}", 1);
		}));

	let Active = match Compositions.iter().find(|Each| Each.ID == Arguments[2])

	{
		Some(Each) => Each,

		None => {
			eprintln!("store: composition `{}` is absent", Arguments[2]);

			std::process::exit(1);
		},
	};

	let Capabilities = S!(crate::Contract::Capability::Read(Store) |> Default);

	let Text = S!(Take_Ok(
		crate::Build::Emit::Composition_Crate::Fn(Active, &Capabilities),

		Each,

		Why,

		{
			Compositional::Fatal!("store: {Why}", 1);
		}
	));

	let Path = std::path::Path::new(&Arguments[3]);

	let Changed =
		S!(Or_Map(std::fs::read_to_string(Path), |Each| Each != Text, true));

	if Changed {
		if let Err(Why) = std::fs::write(Path, &Text) {
			eprintln!("store: {}: {Why}", Path.display());

			std::process::exit(1);
		}
	}

	println!(
		"composition\t{}\t{}\tchanged {}",

		Active.ID,

		Projective::File::Digest_Of::Fn(&Text),

		Changed
	);
}
