//! # Hosted::Test::Behavior::File::WriteChangedAtomic_Preserves_Identical_And_Replaces_Changed: change-gated atomic text persistence
//!
//! ## Contract
//!
//! - `File::WriteChangedAtomic::Fn` MUST create missing parents, report `true`
//!   and persist the bytes for a new or differing target, report `false` and
//!   leave an identical target untouched (mtime preserved), and leave no
//!   temporary sibling behind.

/// `File::WriteChangedAtomic::Fn` skips an identical rewrite without touching
/// the target, then replaces differing bytes atomically.
#[test]
fn Fn() {

	let Root = crate::Support::Root::Fn("HostedWriteChangedAtomic");

	let At = Root.join("nested").join("table.json");

	assert!(
		Hosted::File::WriteChangedAtomic::Fn(&At, "{\"first\":1}")
			.expect("first write must succeed"),

		"a missing target must be written"
	);

	assert_eq!(
		std::fs::read_to_string(&At).expect("read first"),

		"{\"first\":1}"
	);

	// Age the file so an identical rewrite would be observable in its mtime.
	let Aged = std::time::SystemTime::UNIX_EPOCH
		+ std::time::Duration::from_secs(1_600_000_000);

	std::fs::File::options()
		.write(true)
		.open(&At)
		.expect("open for aging")
		.set_modified(Aged)
		.expect("age mtime");

	let Before = std::fs::metadata(&At)
		.expect("metadata before")
		.modified()
		.expect("mtime before");

	assert!(
		!Hosted::File::WriteChangedAtomic::Fn(&At, "{\"first\":1}")
			.expect("identical write must succeed"),

		"identical bytes must report unchanged"
	);

	let After = std::fs::metadata(&At)
		.expect("metadata after")
		.modified()
		.expect("mtime after");

	assert_eq!(After, Before, "identical bytes must not touch the target");

	assert_eq!(
		std::fs::read_to_string(&At).expect("read identical"),

		"{\"first\":1}"
	);

	assert!(
		Hosted::File::WriteChangedAtomic::Fn(&At, "{\"second\":2}")
			.expect("changed write must succeed"),

		"differing bytes must report changed"
	);

	assert_eq!(
		std::fs::read_to_string(&At).expect("read second"),

		"{\"second\":2}"
	);

	let Leftovers:Vec<_> = std::fs::read_dir(At.parent().expect("parent"))
		.expect("list")
		.filter_map(|Entry| Entry.ok())
		.filter(|Entry| Entry.file_name().to_string_lossy().ends_with(".tmp"))
		.collect();

	assert!(Leftovers.is_empty(), "temporary files left behind: {Leftovers:?}");

	let _ = std::fs::remove_dir_all(&Root);
}
