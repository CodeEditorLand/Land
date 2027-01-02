//! # Composite::Test::Version::Version_Parse_Refuses_Invalid_Text: version parse refuses invalid text

#[test]
fn Fn() {
	for Text in [
		"",
		"1",
		"0.",
		".1",
		"0.1.",
		"0.1.2.3",
		"0..1",
		"0.a",
		"a.0",
		"0.1-beta",
		"0.1+build",
		" 0.1",
		"0.1 ",
		"+0.1",
		"-0.1",
		"00.1",
		"0.01",
		"0.1.00",
		"4294967296.0",
		"0.4294967296",
		"0.1.4294967296",
	] {
		assert!(Version::Parse(Text).is_none(), "`{Text}` must be refused");
	}
}

use Composite::Vocabulary::Version::Version::VersionVersion as Version;
