//! # Store::Listener test: one bundled update per commit that touches a watched table

use std::path::PathBuf;

use Store::Listener;

fn Scratch(Name:&str) -> PathBuf {
	let At = std::env::temp_dir().join(format!(
		"land-store-listener-{Name}-{}.redb",
		std::process::id()
	));

	let _ = std::fs::remove_file(&At);

	At
}

fn Row(Id:&str, Table:&str) -> Listener::Type {
	Listener::Type {
		Id:Id.to_string(),
		Table:Table.to_string(),
		Where:String::new(),
		View:"HostEntries.md".to_string(),
	}
}

#[test]
fn a_commit_bundles_every_listener_on_its_tables() {
	let At = Scratch("batch");

	Listener::Write(
		&At,
		&[
			Row("L1", "Host_Entry"),
			Row("L2", "Host_Entry"),
			Row("L3", "Menu"),
		],
	)
	.expect("write listeners");

	Store::HostEntry::Write(
		&At,
		&[Store::HostEntry::Type {
			Host:"Tauri".to_string(),
			From:"a".to_string(),
			To:"b".to_string(),
			Mode:"Disk".to_string(),
		}],
	)
	.expect("write host entry");

	let Batch = Listener::Batch(&At, 0).expect("batch");

	assert_eq!(Batch.len(), 1, "one update per commit");

	assert_eq!(Batch[0].Listeners, vec!["L1", "L2"]);

	let Cursor = Batch[0].Seq;

	assert!(Listener::Batch(&At, Cursor).expect("batch").is_empty());

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_commit_touching_no_watched_table_yields_no_update() {
	let At = Scratch("quiet");

	Listener::Write(&At, &[Row("L3", "Menu")]).expect("write listeners");

	Store::HostEntry::Write(
		&At,
		&[Store::HostEntry::Type {
			Host:"Tauri".to_string(),
			From:"a".to_string(),
			To:"b".to_string(),
			Mode:"Disk".to_string(),
		}],
	)
	.expect("write host entry");

	assert!(Listener::Batch(&At, 0).expect("batch").is_empty());

	let _ = std::fs::remove_file(&At);
}
