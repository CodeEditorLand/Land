//! # Store::Family event-table test: rows are visible in the transaction, gone at commit

use std::path::PathBuf;

use redb::TableDefinition;
use Store::Family;

fn Scratch(Name:&str) -> PathBuf {
	let At = std::env::temp_dir()
		.join(format!("land-store-event-{Name}-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	At
}

const Probe:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Event_Probe");

fn Write(At:&std::path::Path, Event:bool) -> Result<usize, String> {
	let Rows = vec!["a".to_string(), "b".to_string()];

	Family::Write_Rows(
		At,
		"Event_Probe",
		Probe,
		&Rows,
		|Each:&String| Each.clone(),
		|_Store:&std::path::Path, _Each:&String| Ok(()),
		None,
		false,
		None,
		Event,
	)
}

#[test]
fn an_event_write_leaves_no_rows_behind() {
	let At = Scratch("event");

	Write(&At, true).expect("write event");

	let Rows =
		Family::Read_Rows::<String>(&At, Probe, |Each:&String| Each.clone())
			.expect("read probe");

	assert!(Rows.is_empty(), "event rows are cleared at commit");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_plain_write_keeps_its_rows() {
	let At = Scratch("plain");

	Write(&At, false).expect("write plain");

	let Rows =
		Family::Read_Rows::<String>(&At, Probe, |Each:&String| Each.clone())
			.expect("read probe");

	assert_eq!(Rows.len(), 2);

	let _ = std::fs::remove_file(&At);
}
