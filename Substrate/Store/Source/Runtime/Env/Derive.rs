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
		let Ok(File) = std::fs::File::open(&At) else {
			continue;
		};

		let mut Reader = std::io::BufReader::new(File);

		let mut Pairs:Vec<(String, String)> = Vec::new();
	
		let mut Line = String::new();
	
		let mut Failed = false;
	
		loop {
			Line.clear();
	
			match std::io::BufRead::read_line(&mut Reader, &mut Line) {
				Ok(0) => break,
	
				Ok(_) => {},
	
				Err(_) => {
					Failed = true;
	
					break;
				},
			}
	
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

			Pairs.push((Key.to_string(), Value));
		}
	
		if Failed {
			continue;
		}
	
		for (Key, Value) in Pairs {
			let Entry = Row
				.entry(Key)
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
		let Ok(File) = std::fs::File::open(&At) else {
			continue;
		};

		let Relative = Spatial::Path::Relative_Or::Fn(Root, &At);

		let mut Reader = std::io::BufReader::new(File);
	
		let mut Found:Vec<String> = Vec::new();
	
		let mut Line = String::new();
	
		let mut Failed = false;
	
		loop {
			Line.clear();
	
			match std::io::BufRead::read_line(&mut Reader, &mut Line) {
				Ok(0) => break,
	
				Ok(_) => {},
	
				Err(_) => {
					Failed = true;
	
					break;
				},
			}
	
			for Key in Row.keys() {
				if Readers.contains_key(Key)
					|| Found.iter().any(|Each| Each == Key)
				{
					continue;
				}
	
				if Line.contains(Key.as_str()) {
					Found.push(Key.clone());
				}
			}
		}
	
		if Failed {
			continue;
		}
	
		for Key in Found {
			if Readers.contains_key(&Key) {
				continue;
			}

			Readers.insert(Key, Relative.clone());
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
