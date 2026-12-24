//! # LibraryStore::Test::Fanout::a_write_set_fans_out_to_views_and_hooks: a write set fans out to views and hooks
//!
//! ## Contract
//!
//! - `Fn` pins the `a_write_set_fans_out_to_views_and_hooks` case as authored.

#[test]
fn Fn() {
	let At = Scratch("plan");

	View::Write(
		&At,
		&[View::Type {
			Anonymous:false,
			Derivation:"test".to_string(),
			Element:"Store".to_string(),
			ID:"Store/HostEntries".to_string(),
			Key:String::new(),
			Output:"HostEntries.md".to_string(),
			Reads:vec!["Host_Entry".to_string()],
		}],
	)
	.expect("write view");

	Hook::Write(
		&At,
		&[Hook::Type {
			Event:"Write".to_string(),
			ID:"Store/Host_Entry/Keys".to_string(),
			Module:"Store".to_string(),
			Order:1,
			Phase:"After".to_string(),
			Reducer:"Key::Collect".to_string(),
			Table:"Host_Entry".to_string(),
		}],
	)
	.expect("write hook");

	let Plan = Fanout::Plan::Fn(&At, &["Host_Entry".to_string()]).expect("plan");

	assert_eq!(Plan.Views, vec!["Store/HostEntries"]);

	assert_eq!(Plan.Hooks, vec!["Store/Host_Entry/Keys"]);

	let Empty = Fanout::Plan::Fn(&At, &["Menu".to_string()]).expect("empty plan");

	assert!(Empty.Views.is_empty() && Empty.Hooks.is_empty());

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;
use LibraryStore::Flow::Fanout;
use LibraryStore::Flow::Hook;
use LibraryStore::Projection::View;
use crate::Support::Shared::Scratch::Fn as Scratch;
