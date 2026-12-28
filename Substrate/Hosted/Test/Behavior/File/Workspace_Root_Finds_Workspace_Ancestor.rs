//! # Hosted::Test::Behavior::File::Workspace_Root_Finds_Workspace_Ancestor: nearest Cargo workspace
//!
//! ## Contract
//!
//! - `File::Workspace_Root::Fn` MUST return the nearest ancestor whose
//!   `Cargo.toml` declares `[workspace]`, including from a nested directory.

/// `File::Workspace_Root::Fn` walks up to the `[workspace]` manifest.
#[test]
fn Fn() {

	let Root = crate::Support::Root::Fn("HostedWorkspaceRoot");

	let Nested = Root.join("Element").join("Nested");

	std::fs::create_dir_all(&Nested).expect("create nested directory");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.expect("write workspace manifest");

	assert_eq!(Hosted::File::Workspace_Root::Fn(&Nested), Some(Root.clone()));

	let _ = std::fs::remove_dir_all(&Root);
}
