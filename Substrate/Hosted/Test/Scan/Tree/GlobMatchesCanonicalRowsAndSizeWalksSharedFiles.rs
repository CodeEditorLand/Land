//! # Hosted::Test::Scan::Tree::GlobMatchesCanonicalRowsAndSizeWalksSharedFiles:
//! glob matching over canonical rows and shared-walker size
//!
//! ## Contract
//!
//! - `Scan::Tree::Glob` MUST match root, nested, `**`, `?`, brace and exact
//!   patterns over canonical relative rows, prune build/cache directories,
//!   report `(String::new(), 0)` for an empty match or absent base, and refuse
//!   malformed glob syntax through `Result`.
//! - `Scan::Size::Bytes` MUST sum regular files through the shared
//!   `Scan::Files` walker without pruning build/cache directories, return `0`
//!   for an empty directory and report `std::io::ErrorKind::NotFound` for a
//!   missing path.

/// `Scan::Tree::Glob` matches canonical rows and `Scan::Size::Bytes` sums
/// every regular file through the shared walker.
#[test]
fn Fn() {
	let _Guard = crate::Harness::Lock::Fn();

	let Root = crate::Support::Root::Fn("HostedScanGlobSize");

	std::fs::create_dir_all(Root.join("Sub")).unwrap();

	std::fs::create_dir_all(Root.join("Target")).unwrap();

	std::fs::write(Root.join("A.txt"), "one").unwrap();

	std::fs::write(Root.join("Sub").join("D.txt"), "four").unwrap();

	std::fs::write(Root.join("Target").join("C.txt"), "skip").unwrap();

	for Directory in
		["node_modules", ".git", "dist", "out", "bin", "obj", "target"]
	{
		std::fs::create_dir_all(Root.join(Directory)).unwrap();

		std::fs::write(Root.join(Directory).join("Ignored.txt"), "ignored")
			.unwrap();
	}

	let Rows = |Pairs: &[(&str, &str)]| -> (String, u64) {
		let mut Sorted = Pairs.to_vec();

		Sorted.sort_by(|Left, Right| Left.0.cmp(Right.0));

		let mut Manifest: Vec<u8> = Vec::new();

		let mut Total = 0u64;

		for (Relative, Content) in Sorted {
			Manifest.extend_from_slice(Relative.as_bytes());

			Manifest.push(0);

			Manifest.extend_from_slice(
				Digest::Bytes::Fn(Content.as_bytes()).as_bytes(),
			);

			Manifest.push(b'\n');

			Total += Content.len() as u64;
		}

		(Digest::Bytes::Fn(&Manifest), Total)
	};

	// Build/cache directory names are pruned and rows are canonical.
	let (Expected_SHA, Expected_Bytes) =
		Rows(&[("A.txt", "one"), ("Sub/D.txt", "four")]);

	assert_eq!(
		Scan::Tree::Glob(&Root, "**/*.txt").expect("glob"),
		(Expected_SHA.clone(), Expected_Bytes)
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "**").expect("double star glob"),
		(Expected_SHA.clone(), Expected_Bytes)
	);

	assert_eq!(
		Scan::Tree::Directory(&Root).expect("directory prunes Target"),
		(Expected_SHA, Expected_Bytes)
	);

	let (Single_SHA, Single_Bytes) = Rows(&[("A.txt", "one")]);

	assert_eq!(
		Scan::Tree::Glob(&Root, "*.txt").expect("single glob"),
		(Single_SHA.clone(), Single_Bytes)
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "?.txt").expect("question glob"),
		(Single_SHA.clone(), Single_Bytes)
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "{A,Missing}.txt").expect("brace glob"),
		(Single_SHA.clone(), Single_Bytes)
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "A.txt").expect("exact root glob"),
		(Single_SHA, Single_Bytes)
	);

	// An empty match or absent base reports the empty digest, not the digest
	// of empty bytes.
	assert_eq!(
		Scan::Tree::Glob(&Root, "**/*.missing").expect("empty glob"),
		(String::new(), 0)
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "Absent/**/*.txt").expect("absent base glob"),
		(String::new(), 0)
	);

	let (Nested_SHA, Nested_Bytes) = Rows(&[("Sub/D.txt", "four")]);

	assert_eq!(
		Scan::Tree::Glob(&Root, "Sub/*.txt").expect("nested glob"),
		(Nested_SHA.clone(), Nested_Bytes)
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "Sub/D.txt").expect("exact nested glob"),
		(Nested_SHA.clone(), Nested_Bytes)
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "Sub/**/D.txt")
			.expect("middle double star glob"),
		(Nested_SHA.clone(), Nested_Bytes)
	);

	assert_eq!(
		Scan::Tree::Glob(&Root, "**/D.txt").expect("leading double star glob"),
		(Nested_SHA, Nested_Bytes)
	);

	assert!(
		matches!(Scan::Tree::Glob(&Root, "["), Err(Why) if Why.contains("["))
	);

	// Size follows the shared Files walker and sums regular files.
	assert_eq!(Scan::Size::Bytes(&Root.join("A.txt")).expect("file size"), 3);

	// Size walks every regular file (it does not prune build/cache
	// directories): A.txt 3 + Sub/D.txt 4 + Target/C.txt 4 + seven 7-byte
	// ignored files.
	assert_eq!(Scan::Size::Bytes(&Root).expect("tree size"), 60);

	let Empty = Root.join("Empty");

	std::fs::create_dir_all(&Empty).unwrap();

	assert_eq!(Scan::Size::Bytes(&Empty).expect("empty dir size"), 0);

	let Missing_Size = Scan::Size::Bytes(&Root.join("Missing"));

	assert!(
		matches!(&Missing_Size, Err(Why) if Why.kind() == std::io::ErrorKind::NotFound)
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::{Digest, Scan};
