//! # Hosted::Test::Behavior::Workspace::Element_Directories_Skips_Excluded_Workspace_Elements: workspace Element directory filter
//!
//! ## Contract
//!
//! - `Workspace::Read` MUST parse root `[workspace]` members, exclude and
//!   dependency keys; `Workspace::Exclude_List` MUST return the exclude paths;
//!   `Workspace::Excludes_Path` MUST reject an excluded path below the root;
//!   `Workspace::Element_Directories` MUST return sorted non-hidden direct
//!   child directories of `Element` that are not excluded.

/// `Workspace` derives the Element filter from the root manifest exclude list.
#[test]
fn Fn() {

	let Root = crate::Support::Root::Fn("HostedWorkspaceExclude");

	let Element = Root.join("Element");

	std::fs::create_dir_all(Element.join("Water").join("Core"))
		.expect("create excluded element");

	std::fs::create_dir_all(Element.join("Air")).expect("create element");

	std::fs::create_dir_all(Element.join(".Hidden"))
		.expect("create hidden element");

	std::fs::write(Element.join("README.md"), "text")
		.expect("write element file");

	std::fs::write(
		Root.join("Cargo.toml"),

		"[workspace]\nmembers = [\"Element/Air\"]\nexclude = [\"Element/Water\"]\n\n[workspace.dependencies]\nAir = { path = \"Element/Air\" }\n",
	)
	.expect("write workspace manifest");

	let Declaration =
		Hosted::Workspace::Read(&Root).expect("read workspace declaration");

	assert_eq!(Declaration.Members, vec![String::from("Element/Air")]);

	assert_eq!(Declaration.Excluded, vec![String::from("Element/Water")]);

	assert_eq!(Declaration.Dependencies, vec![String::from("Air")]);

	assert_eq!(
		Hosted::Workspace::Exclude_List(&Root),

		vec![String::from("Element/Water")]
	);

	assert_eq!(
		Hosted::Workspace::Relative_Path(
			&Root,

			&Element.join("Water").join("Core")
		),

		"Element/Water/Core"
	);

	assert!(Hosted::Workspace::Excludes_Path(
		&Root,

		&Declaration.Excluded,

		&Element.join("Water").join("Core")
	));

	assert!(!Hosted::Workspace::Excludes_Path(
		&Root,

		&Declaration.Excluded,

		&Element.join("Air")
	));

	assert_eq!(
		Hosted::Workspace::Element_Directories(&Root),

		vec![Element.join("Air")]
	);

	let _ = std::fs::remove_dir_all(&Root);
}
