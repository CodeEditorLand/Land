//! # Hosted::Platform::Process::Verify::Image_Matches: compare expected and observed image basenames

/// Compares expected and observed image basenames.
pub fn Fn(
	Expected: &str,

	Observed: &str,

	Ignore_Case: bool,
) -> bool {
	let Left = File_Name(Expected);

	let Right = File_Name(Observed);

	if Left.is_empty() || Right.is_empty() {
		return false;
	}

	if Ignore_Case { Left.eq_ignore_ascii_case(&Right) } else { Left == Right }
}

use super::File_Name::Fn as File_Name;
