//! # Hosted::Platform::Process::Verify::Contains_Fragment: whether a haystack contains a needle, optionally folding ASCII case

/// Whether `Haystack` contains `Needle`, optionally folding ASCII case.
pub fn Fn(
	Haystack: &str,

	Needle: &str,

	Ignore_Case: bool,
) -> bool {
	if Needle.is_empty() {
		return true;
	}

	if Ignore_Case {
		Haystack.to_ascii_lowercase().contains(&Needle.to_ascii_lowercase())
	} else {
		Haystack.contains(Needle)
	}
}
