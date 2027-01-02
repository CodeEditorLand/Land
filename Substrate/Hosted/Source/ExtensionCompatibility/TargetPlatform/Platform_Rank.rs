//! # Hosted::ExtensionCompatibility::TargetPlatform::Platform_Rank: order a version platform row exact match first, universal second, other platforms last

/// Orders a version's platform row: exact match first, universal second, other
/// platforms last.
pub fn Fn(Platform: &str, Wanted: &str) -> u8 {
	if !Wanted.is_empty()
		&& Wanted != "undefined"
		&& Platform.eq_ignore_ascii_case(Wanted)
	{
		0
	} else if Platform.is_empty() || Platform.eq_ignore_ascii_case("universal")
	{
		1
	} else {
		2
	}
}
