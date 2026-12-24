//! # Factory::Test::Expand::Tree::Tree_Out_With_Provider_Resolves_And_Refuses_Bind: provider tree
//!
//! ## Contract
//!
//! - `Tree::OutWith::Fn` expands a bind through the provider; `Tree::Out::Fn`
//!   without a provider refuses the bind by key and path.

use std::fs;

use Factory::Tree;

use crate::Support::Flags::Struct as Flags;
use crate::Support::Has::Fn as Has;
use crate::Support::TempRoot::Fn as Temp_Root;

#[test]
fn Fn() {
	let Root = Temp_Root("TreeProvider");

	let Authored = Root.join("Authored");

	let Out = Root.join("Out");

	fs::create_dir_all(&Authored).expect("authored dir");

	fs::write(
		Authored.join("Library.rs"),
		"pub fn Enabled() -> bool { T!(Bind(\"enabled\")) }\n",
	)
	.expect("library");

	let Summary = Tree::OutWith::Fn(&Authored, &Out, &["Library.rs"], &Flags)
		.expect("provider tree expands");

	assert_eq!(Summary.Authored, 1);

	assert_eq!(Summary.Changed, 1);

	assert_eq!(Summary.Manifest.Len(), 1);

	let Generated =
		fs::read_to_string(Out.join("Library.rs")).expect("generated");

	assert!(!Generated.contains("T!("), "{Generated}");

	assert!(Has(&Generated, "true"), "{Generated}");

	let Why = Tree::Out::Fn(&Authored, &Root.join("OutEmpty"), &["Library.rs"])
		.expect_err("empty provider must refuse bind");

	assert!(Why.contains("no provider value"), "{Why}");

	assert!(Why.contains("enabled"), "{Why}");

	assert!(Why.contains("Library.rs"), "{Why}");

	let _ = fs::remove_dir_all(&Root);
}
