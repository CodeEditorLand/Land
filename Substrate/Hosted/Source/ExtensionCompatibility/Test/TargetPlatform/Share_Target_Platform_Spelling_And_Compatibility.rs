//! # Hosted::ExtensionCompatibility::Test::TargetPlatform::Share_Target_Platform_Spelling_And_Compatibility: share target platform spelling and compatibility

#[test]
fn Fn() {
	let Host = Current_Target_Platform();

	assert!(Host.contains('-'));

	assert_eq!(Preferred_Platform(""), Host);

	assert_eq!(Preferred_Platform("WIN32-X64"), "win32-x64");

	assert_eq!(Preferred_Platform("bad/platform"), Host);

	assert_eq!(Platform_Rank("win32-x64", "win32-x64"), 0);

	assert_eq!(Platform_Rank("universal", "win32-x64"), 1);

	assert_eq!(Platform_Rank("linux-x64", "win32-x64"), 2);

	assert_eq!(Normalize_Target_Platform("UNIVERSAL"), None);

	assert_eq!(
		Normalize_Target_Platform("Win32-X64"),
		Some(String::from("win32-x64"))
	);

	assert!(
		Target_Platform_Compatible("universal", "win32-x64").Is_Compatible()
	);

	assert!(
		Target_Platform_Compatible("win32-x64", "win32-x64").Is_Compatible()
	);

	assert!(
		Target_Platform_Compatible("linux-x64", "win32-x64")
			.Refusals()
			.iter()
			.any(|Each| matches!(Each, Refusal::PlatformMismatch { .. }))
	);

	assert!(Target_Platform_Compatible("web", "web").Is_Compatible());

	assert!(!Target_Platform_Compatible("win32-x64", "web").Is_Compatible());

	assert_eq!(
		Target_Platform_From_Manifest(&json!({
			"__metadata": { "targetPlatform": "darwin-arm64" }
		})),
		Some(String::from("darwin-arm64"))
	);

	assert_eq!(
		Target_Platform_From_Folder(
			"publisher.ext-1.2.3-win32-x64",
			"publisher.ext",
			"1.2.3"
		),
		Some(String::from("win32-x64"))
	);

	assert_eq!(
		Target_Platform_From_File_Name("publisher.ext-1.2.3@linux-x64"),
		Some(String::from("linux-x64"))
	);

	assert_eq!(
		Target_Platform_From_File_Name("publisher.ext-1.2.3-win32-x64"),
		Some(String::from("win32-x64"))
	);

	assert!(Is_Safe_Registry_Segment("win32-x64"));

	assert!(!Is_Safe_Registry_Segment("../evil"));
}

use serde_json::json;

use crate::ExtensionCompatibility::{
	Answer::Refusal::Enum as Refusal,
	TargetPlatform::{
		Current_Target_Platform::Fn as Current_Target_Platform,
		Is_Safe_Registry_Segment::Fn as Is_Safe_Registry_Segment,
		Normalize_Target_Platform::Fn as Normalize_Target_Platform,
		Platform_Rank::Fn as Platform_Rank,
		Preferred_Platform::Fn as Preferred_Platform,
		Target_Platform_Compatible::Fn as Target_Platform_Compatible,
		Target_Platform_From_File_Name::Fn as Target_Platform_From_File_Name,
		Target_Platform_From_Folder::Fn as Target_Platform_From_Folder,
		Target_Platform_From_Manifest::Fn as Target_Platform_From_Manifest,
	},
};
