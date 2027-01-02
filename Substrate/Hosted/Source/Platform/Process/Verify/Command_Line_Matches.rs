//! # Hosted::Platform::Process::Verify::Command_Line_Matches: whether the observed command line contains every non-empty fragment

/// Whether the observed command line contains every non-empty fragment.
pub fn Fn(
	Command_Line: &str,

	Fragments: &[String],

	Ignore_Case: bool,
) -> bool {
	Fragments
		.iter()
		.filter(|Fragment| !Fragment.is_empty())
		.all(|Fragment| Contains_Fragment(Command_Line, Fragment, Ignore_Case))
}

use super::Contains_Fragment::Fn as Contains_Fragment;
