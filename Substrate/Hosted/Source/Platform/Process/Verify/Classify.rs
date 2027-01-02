//! # Hosted::Platform::Process::Verify::Classify: pure ownership decision for one observed process

/// Pure ownership decision for one observed process.
pub fn Fn(
	Observed: &Observed,

	Expected: &Expected,

	Self_PID: u32,

	Ignore_Case: bool,
) -> Verdict {
	if Observed.PID == Self_PID {
		return Verdict::Self_Process;
	}

	if Observed.PID == 0 || File_Name(&Expected.Image).is_empty() {
		return Verdict::Unverified;
	}

	let Some(Image) = Observed.Image.as_deref() else {
		return Verdict::Unverified;
	};

	if !Image_Matches(&Expected.Image, Image, Ignore_Case) {
		return Verdict::Foreign_Image;
	}

	let Requires_Command_Line = Expected
		.Command_Line_Fragments
		.iter()
		.any(|Fragment| !Fragment.is_empty());

	if Requires_Command_Line {
		let Some(Command_Line) = Observed.Command_Line.as_deref() else {
			return Verdict::Unverified;
		};

		if !Command_Line_Matches(
			Command_Line,
			&Expected.Command_Line_Fragments,
			Ignore_Case,
		) {
			return Verdict::Foreign_Command_Line;
		}
	}

	let Some(Created_At) = Observed.Created_At else {
		return Verdict::Unverified;
	};

	if Created_At >= Expected.Created_Before {
		return Verdict::Newer_Than_Bound;
	}

	Verdict::Stale
}

use super::Command_Line_Matches::Fn as Command_Line_Matches;
use super::Expected::Struct as Expected;
use super::File_Name::Fn as File_Name;
use super::Image_Matches::Fn as Image_Matches;
use super::Observed::Struct as Observed;
use super::Verdict::Enum as Verdict;
