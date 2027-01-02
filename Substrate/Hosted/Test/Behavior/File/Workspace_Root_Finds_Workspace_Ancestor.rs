//! # Hosted::Test::Behavior::File::Workspace_Root_Finds_Workspace_Ancestor: nearest Cargo workspace
//!
//! ## Contract
//!
//! - `File::Reads::Workspace_Root::Fn` MUST return the nearest ancestor whose
//!   `Cargo.toml` declares `[workspace]`, including from a nested directory.
//! - `File::Reads::Workspace_Root::Fn` MUST stream a large manifest line-by-line and
//!   ignore a manifest containing invalid UTF-8 (falling back to the parent).

/// `File::Reads::Workspace_Root::Fn` walks up to the `[workspace]` manifest.
#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn("HostedWorkspaceRoot");

	let Nested = Root.join("Element").join("Nested");

	std::fs::create_dir_all(&Nested).expect("create nested directory");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.expect("write workspace manifest");

	assert_eq!(Hosted::File::Reads::Workspace_Root::Fn(&Nested), Some(Root.clone()));

	let Padding = "x".repeat(200_000);

	std::fs::write(
		Root.join("Cargo.toml"),
		format!("# {Padding}\n[workspace]\nmembers = []\n"),
	)
	.expect("write large workspace manifest");

	assert_eq!(Hosted::File::Reads::Workspace_Root::Fn(&Nested), Some(Root.clone()));

	let mut Invalid = b"[workspace]\n".to_vec();

	Invalid.extend_from_slice(&[0xFFu8; 4]);

	std::fs::write(Nested.join("Cargo.toml"), Invalid)
		.expect("write invalid nested manifest");

	assert_eq!(Hosted::File::Reads::Workspace_Root::Fn(&Nested), Some(Root.clone()));

	std::fs::write(
		Nested.join("Cargo.toml"),
		"[workspace.dependencies]\nfoo = \"1\"\n",
	)
	.expect("write dependency-only nested manifest");

	assert_eq!(Hosted::File::Reads::Workspace_Root::Fn(&Nested), Some(Root.clone()));

	TestSupport::Scratch::Clean::Fn(&Root);
}
