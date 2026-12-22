//! # Hosted::Test::Walk: directory listing and recursive walking
//!
//! ## Contract
//!
//! - `Walk::Files::Fn(<Root>, Some(<Ext>))` MUST return only files with that
//!   extension and MUST be deterministic across calls.
//! - `Walk::Files::Fn(<Root>, None)` MUST return every file under `<Root>`.
//! - `Walk::Entries::Fn(<Root>)` MUST return the direct entries of `<Root>` and
//!   MUST return an empty list for a missing directory (mechanism: `Vec` empty
//!   on error).
//! - `Walk::Directories::Fn(<Root>)` MUST return only the immediate
//!   subdirectories.
//!
//! ## Limits
//!
//! - Uses a temporary tree under the system temp directory and removes it at
//!   the end; a panic leaves it behind.
//! - Symlinks, permission failures and non-UTF-8 names are not covered.
//!
//! Because: file walking is used by generators and gates that must see a
//! stable, filtered file set.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Hosted::Walk;

#[test]
fn Walk_Lists_Files_Entries_And_Directories() {
	let Root =
		std::env::temp_dir().join(format!("HostedWalk-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("A")).unwrap();

	std::fs::create_dir_all(Root.join("B")).unwrap();

	std::fs::write(Root.join("A").join("One.rs"), "fn A() {}\n").unwrap();

	std::fs::write(Root.join("A").join("Two.txt"), "text").unwrap();

	std::fs::write(Root.join("B").join("Three.rs"), "fn B() {}\n").unwrap();

	let Rust = Walk::Files::Fn(&Root, Some("rs"));

	assert_eq!(Rust.len(), 2);

	assert!(Rust.iter().all(|Item| {
		Item.extension().and_then(|Each| Each.to_str()) == Some("rs")
	}));

	assert_eq!(Rust, Walk::Files::Fn(&Root, Some("rs")));

	let All = Walk::Files::Fn(&Root, None);

	assert_eq!(All.len(), 3);

	assert_eq!(Walk::Entries::Fn(&Root).len(), 2);

	assert_eq!(Walk::Directories::Fn(&Root), 2);

	assert!(Walk::Entries::Fn(&Root.join("missing")).is_empty());

	let _ = std::fs::remove_dir_all(&Root);
}
