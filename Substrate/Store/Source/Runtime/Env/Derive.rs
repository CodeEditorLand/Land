//! # LibraryStore::Runtime::Env::Derive

/// Read every `.env.Land*` file at `Root` into one row per key, then walk the
/// source once to find the first reader of each key.
pub fn Fn(Root:&std::path::Path) -> Result<Vec<Type>, String> {

	let Ok(Entries) = std::fs::read_dir(Root) else {
		return Ok(Vec::new());
	};

	let mut Files:Vec<(String, std::path::PathBuf)> = Vec::new();

	for Entry in Entries.flatten() {
		let Name = S!(Entry.file_name() |> Lossy);

		if Name.starts_with(".env.Land") {
			Files.push((Name, Entry.path()));
		}
	}

	Files.sort_by(|A, B| A.0.cmp(&B.0));

	let mut Row:bbtree::unsync::BBTreeMap<String, (Vec<String>, String)> =
		bbtree::unsync::BBTreeMap::new();

	for (Name, At) in Files {
		let Ok(Text) = std::fs::read_to_string(&At) else {
			continue;
		};

		for Line in Text.lines() {
			let Line = Line.trim();

			if Line.is_empty() || Line.starts_with('#') {
				continue;
			}

			let Line = Line.strip_prefix("export ").unwrap_or(Line);

			let Some((Key, Value)) = Line.split_once('=') else {
				continue;
			};

			let Key = Key.trim();

			if Key.is_empty()

				|| !Key
					.chars()
					.all(|Each| Each.is_alphanumeric() || Each == '_')

			{
				continue;
			}

			let Value = Value.trim().trim_matches('"').to_string();

			let Entry = Row
				.entry(Key.to_string())
				.or_insert_with(|| (Vec::new(), String::new()));

			if !Entry.0.contains(&Name) {
				Entry.0.push(Name.clone());
			}

			if Entry.1.is_empty() && !Value.is_empty() {
				Entry.1 = Value;
			}
		}
	}

	// One walk over the source for readers: the shared source list is the one
	// definition of which files the reader scan visits.
	let mut Readers:bbtree::unsync::BBTreeMap<String, String> =
		bbtree::unsync::BBTreeMap::new();

	let Source:Vec<std::path::PathBuf> = super::Sources::Fn(Root);

	for At in Source {
		let Ok(Text) = std::fs::read_to_string(&At) else {
			continue;
		};

		let Relative = Spatial::Path::Relative_Or::Fn(Root, &At);

		for Key in Row.keys() {
			if Readers.contains_key(Key) {
				continue;
			}

			if Text.contains(Key.as_str()) {
				Readers.insert(Key.clone(), Relative.clone());
			}
		}
	}

	Ok(Row
		.into_iter()
		.map(|(Key, (Profiles, Value))| {
			let Reader = S!(Readers.get(&Key).cloned() |> Default);

			let Verdict = if Reader.is_empty() {
				String::from("Orphan")
			} else {
				String::from("Read")
			};

			Type { Key, Profiles, Reader, Value, Verdict }
		})
		.collect())
}

use super::*;
