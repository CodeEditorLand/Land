//! # Hosted::ExtensionCompatibility::Engine::Parse::Engine_Range_Matches: whether a product version and date match one parsed engine range

pub(in crate::ExtensionCompatibility::Engine) fn Fn(
	Parsed: &Engine_Range,

	Current: (u64, u64, u64),

	ProductParts: Option<(u16, u8, u8, u8, u8)>,
) -> bool {
	let (Current_Major, Current_Minor, Current_Patch) = Current;

	let mut MajorBase = Parsed.Major;

	let mut MinorBase = Parsed.Minor;

	let mut PatchBase = Parsed.Patch;

	let mut MajorEqual = Parsed.MajorEqual;

	let mut MinorEqual = Parsed.MinorEqual;

	let mut PatchEqual = Parsed.PatchEqual;

	if Parsed.Caret {
		if MajorBase == 0 {
			PatchEqual = false;
		} else {
			MinorEqual = false;

			PatchEqual = false;
		}
	}

	if Parsed.Minimum {
		if Current_Major > MajorBase {
			return true;
		}

		if Current_Major < MajorBase {
			return false;
		}

		if Current_Minor > MinorBase {
			return true;
		}

		if Current_Minor < MinorBase {
			return false;
		}

		if Current_Patch < PatchBase {
			return false;
		}

		if let (Some(Parts), Some(NotBefore)) = (ProductParts, Parsed.NotBefore)
		{
			if Parts < NotBefore {
				return false;
			}
		}

		return true;
	}

	// Anything < 1.0.0 is compatible with >= 1.0.0, except exact matches.
	if Current_Major == 1
		&& MajorBase == 0
		&& (!MajorEqual || !MinorEqual || !PatchEqual)
	{
		MajorBase = 1;

		MinorBase = 0;

		PatchBase = 0;

		MajorEqual = true;

		MinorEqual = false;

		PatchEqual = false;
	}

	if Current_Major < MajorBase {
		return false;
	}

	if Current_Major > MajorBase {
		return !MajorEqual;
	}

	if Current_Minor < MinorBase {
		return false;
	}

	if Current_Minor > MinorBase {
		return !MinorEqual;
	}

	if Current_Patch < PatchBase {
		return false;
	}

	if Current_Patch > PatchBase {
		return !PatchEqual;
	}

	if let (Some(Parts), Some(NotBefore)) = (ProductParts, Parsed.NotBefore) {
		if Parts < NotBefore {
			return false;
		}
	}

	true
}

use super::Engine_Range::Struct as Engine_Range;
