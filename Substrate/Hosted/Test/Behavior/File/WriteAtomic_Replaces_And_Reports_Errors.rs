//! # Hosted::Test::Behavior::File::WriteAtomic_Replaces_And_Reports_Errors: atomic text persistence
//!
//! ## Contract
//!
//! - `File::Writes::WriteAtomic::Fn` MUST create missing parents, replace an existing
//!   target, leave no temporary sibling behind and report a blocked parent as
//!   `Err` naming the failing path.

/// `File::Writes::WriteAtomic::Fn` persists through a sibling temporary, replaces an
/// existing target and reports a blocked parent without leaving temporaries.
#[test]
fn Fn() {
	let Root = crate::Support::Root::Fn("HostedWriteAtomic");

	let At = Root.join("nested").join("settings.json");

	assert!(Hosted::File::Writes::WriteAtomic::Fn(&At, "{\"first\":1}").is_ok());

	assert_eq!(
		std::fs::read_to_string(&At).expect("read first"),
		"{\"first\":1}"
	);

	assert!(Hosted::File::Writes::WriteAtomic::Fn(&At, "{\"second\":2}").is_ok());

	assert_eq!(
		std::fs::read_to_string(&At).expect("read second"),
		"{\"second\":2}"
	);

	let Leftovers: Vec<_> = std::fs::read_dir(At.parent().expect("parent"))
		.expect("list")
		.filter_map(|Entry| Entry.ok())
		.filter(|Entry| Entry.file_name().to_string_lossy().ends_with(".tmp"))
		.collect();

	assert!(Leftovers.is_empty(), "temporary files left behind: {Leftovers:?}");

	let Blocked = Root.join("blocked");

	std::fs::write(&Blocked, "not a directory").expect("write blocker");

	let Impossible = Blocked.join("child.txt");

	let Error = Hosted::File::Writes::WriteAtomic::Fn(&Impossible, "text")
		.expect_err("a file cannot be a parent directory");

	assert!(
		Error.contains("blocked"),
		"error must name the failing parent: {Error}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}
