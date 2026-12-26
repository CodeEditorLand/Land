//! # CLI::Run::Query::Composition: the `Composition` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Composition` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	// Store composition <store> <id> [output path]
	if Arguments.len() < 3 {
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

	let Out = Arguments.get(3).map(|Each| Each.clone()).unwrap_or_else(|| {
		String::from("Substrate/Composition/Source/Library.rs")
	});

	let Path = std::path::Path::new(&Out);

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
