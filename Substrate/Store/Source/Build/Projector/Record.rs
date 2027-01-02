//! # LibraryStore::Build::Projector::Record: record the run as a Receipt: the digest of every file the run wrote

/// Record the run as a Receipt: the digest of every file the run wrote.
pub(super) fn Fn(Store: &Path, Element: &str, Files: &[PathBuf]) {
	if Files.is_empty() {
		return;
	}

	let mut Parts: Vec<String> = Vec::new();

	for At in Files {
		let Name = S!(At |> Name |> Or("Model"));

		let Digest = match Hosted::Digest::Stream::Read_Text(At) {
			Ok((Digest, _)) => Digest,

			Err(_) => Projective::File::Digest_Of::Fn(""),
		};

		Parts.push(format!("{Name}={Digest}"));
	}

	// The receipt records the selection it was projected under: the same files
	// under a different active composition/destination digest to a different
	// output digest.
	let Selection = crate::Contract::Selection::Active::Fn(Store)
		.map(|Each| format!("{}+{}", Each.Composition, Each.Host))
		.unwrap_or_else(|_| String::from("none"));

	Parts.push(format!(
		"Selection={}",
		Projective::File::Digest_Of::Fn(&Selection)
	));

	let Output = Projective::File::Digest_Of::Fn(&Parts.join(";"));

	let Short: String = Output.chars().take(12).collect();

	let Projection = format!("Element/{Element}/Model");

	if let Err(Why) = crate::Workflow::Receipt::Write_With(
		Store,
		&[crate::Workflow::Receipt::Type {
			Element: Element.to_string(),

			Gate: String::from("cargo test -p Build"),

			ID: format!("project:{Short}"),

			Output,

			Revision: String::from("working-tree"),

			Rule: String::from("store:project"),

			Verdict: String::from("projected"),
		}],
		"store:project",
		&Projection,
	) {
		Hosted::BestEffort_Stderr!("store: receipt refused: {Why}");
	}
}

use super::*;
