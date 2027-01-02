//! # Hosted::Test::Behavior::File::Clear_Removes_And_Recreates: clear a directory
//!
//! ## Contract
//!
//! - `File::Writes::Clear::Fn` MUST remove a stale tree, recreate the directory empty
//!   and treat a missing directory as already clear.

/// `File::Writes::Clear::Fn` empties an existing tree and creates a missing one.
#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn("HostedClear");

	let At = Root.join("target");

	std::fs::create_dir_all(At.join("stale")).expect("create stale tree");

	std::fs::write(At.join("stale").join("file.txt"), "stale")
		.expect("write stale file");

	assert!(Hosted::File::Writes::Clear::Fn(&At).is_ok());

	assert!(At.is_dir());

	assert_eq!(
		std::fs::read_dir(&At).expect("list cleared").count(),
		0,
		"clear must remove the stale tree"
	);

	let Missing = Root.join("missing");

	assert!(Hosted::File::Writes::Clear::Fn(&Missing).is_ok());

	assert!(Missing.is_dir());

	let _ = std::fs::remove_dir_all(&Root);
}
