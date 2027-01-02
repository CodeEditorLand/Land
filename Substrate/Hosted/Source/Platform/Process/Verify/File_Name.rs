//! # Hosted::Platform::Process::Verify::File_Name: basename of an image path or bare image name

/// Returns the basename of an image path or bare image name.
pub fn Fn(Value: &str) -> String {
	let Trimmed = Value.trim().trim_matches('"');

	Trimmed.rsplit(['\\', '/']).next().unwrap_or("").to_string()
}
