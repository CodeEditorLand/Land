//! # Hosted::Code::EnvKeys: literal env keys read by a source text
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Prefixes>, <Into>)`: inserts the literal keys read via
//!   `option_env!`, `env!`, `env::var`, `process.env[...]` and `process.env.X`
//!   in the named namespaces.
//! - `Read(<Path>, <Prefixes>, <Into>) -> io::Result<()>`: the same scan over
//!   one UTF-8 file streamed line by line through a buffered reader; it never
//!   loads the whole file into memory and inserts into `Into` only after the
//!   file was read successfully, so a read or UTF-8 error leaves `Into`
//!   unchanged (the caller skips the file).
//! - `MUST` filter every candidate key through `EnvKey::Fn` (mechanism:
//!   `EnvKey::Fn`).
//!
//! ## Limits
//!
//! - Textual (marker scan), not AST-based; computed keys and aliases are not
//!   seen.
//! - `process.env.X` keys stop at the first non-alphanumeric/underscore
//!   character.
//! - `Read` keeps one collector per open marker occurrence until its closing
//!   quote/terminator, so memory is bounded by the longest open key rather than
//!   the file.

/// Collect the literal env keys one text reads in the named namespaces:
/// `option_env!("X")`, `env!("X")`, `env::var("X")`, `process.env["X"]` and
/// `process.env.X`.
pub fn Fn(Text: &str, Prefixes: &[&str], Into: &mut BBTreeSet<String>) {
	for Marker in ["option_env!(\"", "env!(\"", "env::var(\"", "process.env[\""]
	{
		let mut Rest = Text;

		while let Some(At) = Rest.find(Marker) {
			Rest = &Rest[At + Marker.len()..];

			if let Some(End) = Rest.find('"') {
				let Key = &Rest[..End];

				if super::EnvKey::Fn(Key, Prefixes) {
					Into.insert(Key.to_string());
				}
			}
		}
	}

	let Marker = "process.env.";

	let mut Rest = Text;

	while let Some(At) = Rest.find(Marker) {
		Rest = &Rest[At + Marker.len()..];

		let Key: String = Rest
			.chars()
			.take_while(|Each| Each.is_ascii_alphanumeric() || *Each == '_')
			.collect();

		if super::EnvKey::Fn(&Key, Prefixes) {
			Into.insert(Key);
		}
	}
}

/// Collect the literal env keys one file reads in the named namespaces,
/// streaming the file line by line through a buffered reader.
///
/// # Errors
///
/// Returns the underlying I/O error when the file cannot be opened or read as
/// UTF-8; `Into` is left unchanged in that case.
pub fn Read(
	Path: &Path,

	Prefixes: &[&str],

	Into: &mut BBTreeSet<String>,
) -> io::Result<()> {
	let File = std::fs::File::open(Path)?;

	let mut Reader = std::io::BufReader::new(File);

	let Markers: Vec<(Vec<char>, bool)> = [
		("option_env!(\"", true),
		("env!(\"", true),
		("env::var(\"", true),
		("process.env[\"", true),
		("process.env.", false),
	]
	.iter()
	.map(|(Text, Quote)| (Text.chars().collect::<Vec<char>>(), *Quote))
	.collect();

	let mut Progress: Vec<usize> = vec![0; Markers.len()];

	let mut Collectors: Vec<(bool, String)> = Vec::new();

	let mut Local: BBTreeSet<String> = BBTreeSet::new();

	let mut Line = String::new();

	loop {
		Line.clear();

		if std::io::BufRead::read_line(&mut Reader, &mut Line)? == 0 {
			break;
		}

		for Character in Line.chars() {
			let mut Index = 0;

			while Index < Collectors.len() {
				let (Quote, Key) = &mut Collectors[Index];

				let Done = if *Quote {
					if Character == '"' {
						true
					} else {
						Key.push(Character);

						false
					}
				} else if Character.is_ascii_alphanumeric() || Character == '_'
				{
					Key.push(Character);

					false
				} else {
					true
				};

				if Done {
					let (_, Key) = Collectors.swap_remove(Index);

					if super::EnvKey::Fn(&Key, Prefixes) {
						Local.insert(Key);
					}
				} else {
					Index += 1;
				}
			}

			for (Marker_Index, (Marker, Quote)) in Markers.iter().enumerate() {
				let At = Progress[Marker_Index];

				if Character == Marker[At] {
					let Next = At + 1;

					if Next == Marker.len() {
						Collectors.push((*Quote, String::new()));

						Progress[Marker_Index] = 0;
					} else {
						Progress[Marker_Index] = Next;
					}
				} else {
					Progress[Marker_Index] =
						if Character == Marker[0] { 1 } else { 0 };
				}
			}
		}
	}

	for (Quote, Key) in Collectors {
		if !Quote && super::EnvKey::Fn(&Key, Prefixes) {
			Local.insert(Key);
		}
	}

	for Each in Local {
		Into.insert(Each);
	}

	Ok(())
}

use std::{io, path::Path};

use bbtree::unsync::BBTreeSet;
