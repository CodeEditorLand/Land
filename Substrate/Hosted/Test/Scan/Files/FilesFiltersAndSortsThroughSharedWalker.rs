//! # Hosted::Test::Scan::Files::FilesFiltersAndSortsThroughSharedWalker: filtered
//! and sorted shared walker
//!
//! ## Contract
//!
//! - `Scan::Files::{Fn, Try}` MUST apply extension, suffix, skip-directory,
//!   skip-directory-prefix, maximum-byte and `Skip_File` filters in
//!   deterministic sorted order, and MUST apply `Excluded` only when both
//!   `Excluded` and `Root` are present.
//! - `Scan::Files::Fn` MUST return an empty list for a missing root, while
//!   `Scan::Files::Try` with `Refuse_Errors` MUST refuse a missing directory or
//!   a file root through `Result` naming the path.

/// `Scan::Files` filters and sorts entries through the shared walker and
/// refuses invalid roots only through `Try`.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanFiles");

	std::fs::create_dir_all(Root.join("Sub")).unwrap();

	std::fs::create_dir_all(Root.join("Test")).unwrap();

	std::fs::write(Root.join("A.ts"), "a").unwrap();

	std::fs::write(Root.join("B.rs"), "b").unwrap();

	std::fs::write(Root.join("Test").join("C.ts"), "c").unwrap();

	std::fs::write(Root.join("Sub").join("D.rs"), "d").unwrap();

	std::fs::write(Root.join("Sub").join("E.test.ts"), "e").unwrap();

	std::fs::create_dir_all(Root.join("Temp")).unwrap();

	std::fs::write(Root.join("Small.txt"), "abc").unwrap();

	std::fs::write(Root.join("Large.txt"), "abcdef").unwrap();

	std::fs::write(Root.join("Temp").join("C.txt"), "x").unwrap();

	let Rust = Scan::Files::Try(
		&Root,
		&Scan::Options::ScanOptionsRow {
			Extensions: &["rs"],
			Skip_Directories: &["Test"],
			Follow_Links: true,
			Refuse_Errors: true,
			..Scan::Options::ScanOptionsRow::default()
		},
	)
	.expect("rust scan");

	assert_eq!(Rust, vec![Root.join("B.rs"), Root.join("Sub").join("D.rs")]);

	let TypeScript = Scan::Files::Fn(
		&Root,
		&Scan::Options::ScanOptionsRow {
			Extensions: &["ts"],
			Suffixes: &[".ts"],
			Skip_Directories: &["Test"],
			Skip_File: Some(&|Name| Name.contains(".test.")),
			Follow_Links: true,
			..Scan::Options::ScanOptionsRow::default()
		},
	);

	assert_eq!(TypeScript, vec![Root.join("A.ts")]);

	let Bounded = Scan::Files::Fn(
		&Root,
		&Scan::Options::ScanOptionsRow {
			Extensions: &["txt"],
			Max_Bytes: Some(3),
			Skip_Directory_Prefix: &["Temp"],
			Follow_Links: true,
			..Scan::Options::ScanOptionsRow::default()
		},
	);

	assert_eq!(Bounded, vec![Root.join("Small.txt")]);

	std::fs::create_dir_all(Root.join("Skipped")).unwrap();

	std::fs::write(Root.join("Skipped").join("X.txt"), "x").unwrap();

	let Excluded = vec![String::from("Skipped")];

	let Filtered = Scan::Files::Fn(
		&Root,
		&Scan::Options::ScanOptionsRow {
			Extensions: &["txt"],
			Max_Bytes: Some(3),
			Skip_Directory_Prefix: &["Temp"],
			Excluded: Excluded.as_slice(),
			Root: Some(Root.as_path()),
			Follow_Links: true,
			..Scan::Options::ScanOptionsRow::default()
		},
	);

	assert_eq!(Filtered, vec![Root.join("Small.txt")]);

	// Exclusions apply only when both Excluded and Root are present.
	let Unrooted = Scan::Files::Fn(
		&Root,
		&Scan::Options::ScanOptionsRow {
			Extensions: &["txt"],
			Max_Bytes: Some(3),
			Skip_Directory_Prefix: &["Temp"],
			Excluded: &Excluded,
			Root: None,
			Follow_Links: true,
			..Scan::Options::ScanOptionsRow::default()
		},
	);

	assert_eq!(
		Unrooted,
		vec![Root.join("Skipped").join("X.txt"), Root.join("Small.txt")]
	);

	std::fs::write(Root.join("Zero.txt"), b"").unwrap();

	let Zero = Scan::Files::Fn(
		&Root,
		&Scan::Options::ScanOptionsRow {
			Extensions: &["txt"],
			Max_Bytes: Some(0),
			Skip_Directory_Prefix: &["Temp"],
			Follow_Links: true,
			..Scan::Options::ScanOptionsRow::default()
		},
	);

	assert_eq!(Zero, vec![Root.join("Zero.txt")]);

	let All = Scan::Files::Fn(&Root, &Scan::Options::ScanOptionsRow::Empty());

	assert!(All.contains(&Root.join("A.ts")));

	assert!(All.contains(&Root.join("Skipped").join("X.txt")));

	assert!(All.contains(&Root.join("Temp").join("C.txt")));

	assert!(All.contains(&Root.join("Zero.txt")));

	assert!(
		Scan::Files::Fn(
			&Root.join("missing"),
			&Scan::Options::ScanOptionsRow::default()
		)
		.is_empty()
	);

	let Err(Missing_Error) = Scan::Files::Try(
		&Root.join("missing"),
		&Scan::Options::ScanOptionsRow {
			Refuse_Errors: true,
			..Scan::Options::ScanOptionsRow::default()
		},
	) else {
		panic!("missing root must fail");
	};

	assert!(Missing_Error.contains("missing"));

	let Err(File_Error) = Scan::Files::Try(
		&Root.join("A.ts"),
		&Scan::Options::ScanOptionsRow {
			Refuse_Errors: true,
			..Scan::Options::ScanOptionsRow::default()
		},
	) else {
		panic!("file root must fail");
	};

	assert!(File_Error.contains("A.ts"));

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Scan;
