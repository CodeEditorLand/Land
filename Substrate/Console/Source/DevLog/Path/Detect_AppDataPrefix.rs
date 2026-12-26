//! # DevLog::Path::Detect_AppDataPrefix: detect the app-data prefix once

pub(in crate::DevLog) fn Fn() -> Option<String> {

	let Ok(Home) = std::env::var("HOME") else {
		return None;
	};

	let Base = format!("{}/Library/Application Support", Home);

	let Ok(Entries) = std::fs::read_dir(&Base) else {
		return None;
	};

	let mut Names:Vec<String> = Entries
		.flatten()
		.filter_map(|Entry| {
			let Name = Entry.file_name().to_string_lossy().to_string();

			(Name.starts_with("land.editor.") && Name.contains("mountain"))
				.then_some(Name)
		})
		.collect();

	Names.sort();

	Names.first().map(|Name| format!("{}/{}", Base, Name))
}
