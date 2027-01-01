//! # Hosted::Persistence::Test: deterministic persistence owner tests
//!
//! ## Contract
//!
//! - Exercises legacy bare-map migration, versioned envelope writes, atomic
//!   temporary cleanup, corruption backup and refusal of future versions or
//!   foreign schemas.
//! - Exercises committed `Set`/`Clear` change notifications, coalesced queued
//!   snapshots, generation ordering against a stale queued snapshot, shared
//!   per-path stores and `Flush_All`.
//! - Scratch files live under the OS temp directory; tests serialize on one
//!   module lock because the store registry is process-wide.

static Test_Lock:Mutex<()> = Mutex::new(());

#[test]
fn Migrate_Legacy_Map_And_Save_Versioned_Envelope() {

	let _Guard =
		Test_Lock.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Path = Temp_Path("legacy");

	let Parent = Path.parent().expect("temp parent").to_path_buf();

	fs::create_dir_all(&Parent).expect("create temp directory");

	fs::write(&Path, r#"{ "alpha": {"n":1}, "beta": [1,2,3], "null": null }"#)
		.expect("write legacy map");

	let Store =
		Store::Open(&Path, Options::New("memento")).expect("open store");

	let Loaded = Store.Load().expect("load legacy map");

	assert!(Loaded.Migrated);

	assert!(!Loaded.Missing);

	assert_eq!(Loaded.Record.Version, CurrentVersion);

	assert_eq!(Loaded.Record.Schema, "memento");

	assert_eq!(Loaded.Record.Entries.get("alpha"), Some(&json!({ "n":1 })));

	assert_eq!(Loaded.Record.Entries.get("null"), Some(&Value::Null));

	assert_eq!(Loaded.Record.Entries.len(), 3);

	let Saved = Store.Save(&Loaded.Record.Entries).expect("save record");

	assert_eq!(Saved.Version, CurrentVersion);

	assert_eq!(Saved.Schema, "memento");

	assert_eq!(Saved.Format, Format);

	let Raw:Value = serde_json::from_str(
		&fs::read_to_string(&Path).expect("read saved record"),
	)
	.expect("parse saved record");

	assert_eq!(Raw.get("format").and_then(Value::as_str), Some(Format));

	assert_eq!(Raw.get("schema").and_then(Value::as_str), Some("memento"));

	assert_eq!(
		Raw.get("version").and_then(Value::as_u64),

		Some(u64::from(CurrentVersion))
	);

	assert_eq!(
		Raw.get("entries")
			.and_then(Value::as_object)
			.map(|Entries| Entries.len()),

		Some(3)
	);

	let Reloaded = Store::Open(&Path, Options::New("memento"))
		.expect("reopen store")
		.Load()
		.expect("reload record");

	assert!(!Reloaded.Migrated);

	assert_eq!(Reloaded.Record.Entries, Saved.Entries);

	let Leftover_Temp = fs::read_dir(&Parent)
		.expect("read temp directory")
		.flatten()
		.any(|Entry| Entry.file_name().to_string_lossy().ends_with(".tmp"));

	assert!(!Leftover_Temp, "atomic write must remove its temporary file");

	let _ = fs::remove_dir_all(&Parent);
}

#[test]
fn Back_Up_Corrupt_Payload_And_Refuse_Future_Version() {

	let _Guard =
		Test_Lock.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Path = Temp_Path("corrupt");

	let Parent = Path.parent().expect("temp parent").to_path_buf();

	fs::create_dir_all(&Parent).expect("create temp directory");

	fs::write(&Path, "{ not json").expect("write corrupt payload");

	let Store =
		Store::Open(&Path, Options::New("memento")).expect("open store");

	let Err(Cause) = Store.Load() else {
		panic!("corrupt payload must fail to load");
	};

	assert!(matches!(Cause, Error::Serialization { .. }));

	let Backups:Vec<String> = fs::read_dir(&Parent)
		.expect("read temp directory")
		.flatten()
		.map(|Entry| Entry.file_name().to_string_lossy().into_owned())
		.filter(|Name| Name.contains(".json.corrupted."))
		.collect();

	assert_eq!(Backups.len(), 1);

	assert_eq!(
		fs::read_to_string(Parent.join(&Backups[0])).expect("read backup"),

		"{ not json"
	);

	assert!(Store.Load_Or_Default().Entries.is_empty());

	let Future_Path = Parent.join("future.json");

	fs::write(
		&Future_Path,

		serde_json::to_string(&json!({
			"entries": {},
			"format": Format,
			"schema": "memento",
			"updated": 0,
			"version": CurrentVersion + 1,
		}))
		.expect("encode future record"),
	)
	.expect("write future record");

	let Future_Store = Store::Open(&Future_Path, Options::New("memento"))
		.expect("open future");

	assert!(matches!(
		Future_Store.Load(),

		Err(Error::UnsupportedVersion { .. })
	));

	assert!(matches!(
		Store::Open(&Path, Options::New("other-schema")),

		Err(Error::SchemaMismatch { .. })
	));

	let _ = fs::remove_dir_all(&Parent);
}

#[test]
fn Report_Set_And_Clear_Change_Notifications() {

	let _Guard =
		Test_Lock.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Path = Temp_Path("changes");

	let Parent = Path.parent().expect("temp parent").to_path_buf();

	let Store =
		Store::Open(&Path, Options::New("memento")).expect("open store");

	let mut Receiver = Store.Subscribe();

	let First = Entries(&[("alpha", json!(1)), ("beta", json!(2))]);

	Store.Save(&First).expect("save first snapshot");

	let First_A = Receiver.try_recv().expect("first set event");

	let First_B = Receiver.try_recv().expect("second set event");

	assert_eq!(First_A.Path, Path);

	assert_eq!(First_A.Schema, "memento");

	assert_eq!(First_A.Version, CurrentVersion);

	match &First_A.Kind {
		Kind::Set { Key, Old, New } => {
			assert_eq!(Key.as_str(), "alpha");

			assert_eq!(*Old, None);

			assert_eq!(*New, json!(1));
		},

		Other => panic!("unexpected change: {Other:?}"),
	}

	match &First_B.Kind {
		Kind::Set { Key, Old, New } => {
			assert_eq!(Key.as_str(), "beta");

			assert_eq!(*Old, None);

			assert_eq!(*New, json!(2));
		},

		Other => panic!("unexpected change: {Other:?}"),
	}

	let Second = Entries(&[("alpha", json!(3)), ("gamma", json!(4))]);

	Store.Save(&Second).expect("save second snapshot");

	let mut Seen = Vec::new();

	while let Ok(Event) = Receiver.try_recv() {
		Seen.push(Event);
	}

	assert!(Seen.iter().any(|Event| {
		matches!(
			&Event.Kind,

			Kind::Set { Key, Old:Some(Old), New }
				if Key.as_str() == "alpha" && *Old == json!(1) && *New == json!(3)
		)
	}));

	assert!(Seen.iter().any(|Event| {
		matches!(
			&Event.Kind,

			Kind::Clear { Key, Old }
				if Key.as_str() == "beta" && *Old == json!(2)
		)
	}));

	assert!(Seen.iter().any(|Event| {
		matches!(
			&Event.Kind,

			Kind::Set { Key, Old:None, New }
				if Key.as_str() == "gamma" && *New == json!(4)
		)
	}));

	Store.Save(&Second).expect("save unchanged snapshot");

	assert!(
		Receiver.try_recv().is_err(),

		"unchanged snapshot must not emit a change event"
	);

	let _ = fs::remove_dir_all(&Parent);
}

#[test]
fn Coalesce_Latest_Snapshot_And_Keep_Save_Ahead_Of_Stale_Queue() {

	let _Guard =
		Test_Lock.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Path = Temp_Path("queue");

	let Parent = Path.parent().expect("temp parent").to_path_buf();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let Store = Store::Open(
			&Path,

			Options::New("memento").With_Debounce_Millis(60_000),
		)
		.expect("open store");

		Store.Queue(Entries(&[("first", json!(1))]));

		Store.Queue(Entries(&[("second", json!(2))]));

		assert!(Store.Pending());

		let Flushed = Store
			.Flush()
			.expect("flush queued snapshot")
			.expect("queued snapshot written");

		assert_eq!(Flushed.Entries.get("second"), Some(&json!(2)));

		assert_eq!(Flushed.Entries.get("first"), None);

		assert!(!Store.Pending());

		let Loaded = Store.Load().expect("load flushed snapshot");

		assert_eq!(Loaded.Record.Entries.get("second"), Some(&json!(2)));

		Store.Queue(Entries(&[("stale", json!(1))]));

		Store
			.Save(&Entries(&[("newer", json!(3))]))
			.expect("save newer snapshot");

		assert!(
			Store.Flush().expect("flush stale snapshot").is_none(),

			"stale queued snapshot must be skipped"
		);

		let Loaded = Store.Load().expect("load newer snapshot");

		assert_eq!(Loaded.Record.Entries.get("newer"), Some(&json!(3)));

		assert_eq!(Loaded.Record.Entries.get("stale"), None);
	});

	let _ = fs::remove_dir_all(&Parent);
}

#[test]
fn Share_Ordering_And_Notifications_Per_Path() {

	let _Guard =
		Test_Lock.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Path = Temp_Path("shared");

	let Parent = Path.parent().expect("temp parent").to_path_buf();

	let First =
		Store::Open(&Path, Options::New("memento")).expect("open first");

	let Second =
		Store::Open(&Path, Options::New("memento")).expect("open second");

	let mut Receiver = Second.Subscribe();

	First
		.Save(&Entries(&[("shared", json!(true))]))
		.expect("save shared store");

	let Event = Receiver.try_recv().expect("shared change event");

	assert_eq!(Event.Path, Path);

	assert!(matches!(
		Store::Open(&Path, Options::New("other-schema")),

		Err(Error::SchemaMismatch { .. })
	));

	let _ = fs::remove_dir_all(&Parent);
}

#[test]
fn Read_Lazy_Queue_Snapshot_At_Flush_Time() {

	let _Guard =
		Test_Lock.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Path = Temp_Path("lazy");

	let Parent = Path.parent().expect("temp parent").to_path_buf();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let Store = Store::Open(
			&Path,

			Options::New("memento").With_Debounce_Millis(60_000),
		)
		.expect("open store");

		let Live = Arc::new(Mutex::new(Entries(&[("value", json!(1))])));

		let Snapshot_Live = Arc::clone(&Live);

		Store.Queue_Lazy(move || {
			Snapshot_Live
				.lock()
				.unwrap_or_else(|Poisoned| Poisoned.into_inner())
				.clone()
		});

		*Live.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner()) =
			Entries(&[("value", json!(2))]);

		let Flushed = Store
			.Flush()
			.expect("flush lazy snapshot")
			.expect("lazy snapshot written");

		assert_eq!(Flushed.Entries.get("value"), Some(&json!(2)));
	});

	let _ = fs::remove_dir_all(&Parent);
}

#[test]
fn Flush_All_Pending_Live_Stores() {

	let _Guard =
		Test_Lock.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Path = Temp_Path("flush-all");

	let Parent = Path.parent().expect("temp parent").to_path_buf();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let Store = Store::Open(
			&Path,

			Options::New("memento").With_Debounce_Millis(60_000),
		)
		.expect("open store");

		Store.Queue(Entries(&[("all", json!(7))]));

		Store::Flush_All().expect("flush all live stores");

		assert!(!Store.Pending());

		let Loaded = Store.Load().expect("load flushed snapshot");

		assert_eq!(Loaded.Record.Entries.get("all"), Some(&json!(7)));
	});

	let _ = fs::remove_dir_all(&Parent);
}

#[test]
fn Keep_Schema_Registry_Identifiers_Unique_And_Resolvable() {

	let mut Unique:BBTreeSet<&str> = BBTreeSet::new();

	for Schema in Schema_Registry::All {
		assert!(!Schema.Identifier.is_empty());

		assert!(Schema.Version >= 1);

		assert!(Unique.insert(Schema.Identifier));

		let Found = Schema_Registry::Find(Schema.Identifier).expect("declared schema");

		assert_eq!(Found.Version, Schema.Version);
	}

	assert!(Schema_Registry::Find("undeclared").is_none());

	assert_eq!(Schema_Registry::Resolve("undeclared").Version, CurrentVersion);
}

#[test]
fn Round_Trip_And_Validate_Schema_Codec_Entries() {

	let Schema = Schema_Registry::Resolve("sync-userdata");

	let Valid =
		Entries(&[("data", json!({"theme":"dark"})), ("updatedAt", json!(10))]);

	let Text = Codec::Encode(Schema, &Valid).expect("encode entries");

	assert_eq!(Codec::Decode(Schema, &Text).expect("decode entries"), Valid);

	assert!(Codec::Decode(Schema, r#"{"data":[],"updatedAt":1}"#).is_err());

	assert!(Codec::Encode(Schema, &Entries(&[("data", json!({}))])).is_err());

	let Dynamic = Schema_Registry::Resolve("dynamic-keybindings");

	assert!(
		Codec::Encode(Dynamic, &Entries(&[("bindings", json!([]))])).is_ok()
	);

	assert!(
		Codec::Encode(Dynamic, &Entries(&[("bindings", json!({}))])).is_err()
	);
}

#[test]
fn Migrate_Legacy_Keybinding_Array_And_Refuse_Non_Array() {

	let _Guard =
		Test_Lock.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Path = Temp_Path("dynamic-keybindings");

	let Parent = Path.parent().expect("temp parent").to_path_buf();

	fs::create_dir_all(&Parent).expect("create temp directory");

	fs::write(&Path, r#"[{"command":"alpha","key":"ctrl+a"}]"#)
		.expect("write legacy array");

	let Store = Store::Open(&Path, Options::New("dynamic-keybindings"))
		.expect("open store");

	let Loaded = Store.Load().expect("load legacy array");

	assert!(Loaded.Migrated);

	assert_eq!(Loaded.Record.Version, 1);

	assert_eq!(
		Loaded.Record.Entries.get("bindings"),

		Some(&json!([{"command":"alpha","key":"ctrl+a"}]))
	);

	let Saved = Store.Save(&Loaded.Record.Entries).expect("save record");

	assert_eq!(Saved.Version, 1);

	let Raw:Value =
		serde_json::from_str(&fs::read_to_string(&Path).expect("read saved"))
			.expect("parse saved");

	assert_eq!(
		Raw.get("schema").and_then(Value::as_str),

		Some("dynamic-keybindings")
	);

	assert_eq!(
		Raw.get("entries")
			.and_then(|Entries| Entries.get("bindings"))
			.and_then(Value::as_array)
			.map(Vec::len),

		Some(1)
	);

	let Malformed = Parent.join("malformed.json");

	fs::write(&Malformed, "{}").expect("write non-array legacy payload");

	let Malformed_Store =
		Store::Open(&Malformed, Options::New("dynamic-keybindings"))
			.expect("open malformed store");

	assert!(matches!(Malformed_Store.Load(), Err(Error::Serialization { .. })));

	let mut Missing_Bindings = BBTreeMap::new();

	Missing_Bindings.insert("other".to_string(), json!(true));

	assert!(matches!(
		Store.Save(&Missing_Bindings),

		Err(Error::Validation { .. })
	));

	let _ = fs::remove_dir_all(&Parent);
}

#[test]
fn Validate_And_Save_Sync_Userdata_Typed_Record() {

	let _Guard =
		Test_Lock.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Path = Temp_Path("sync-userdata");

	let Parent = Path.parent().expect("temp parent").to_path_buf();

	fs::create_dir_all(&Parent).expect("create temp directory");

	fs::write(
		&Path,

		r#"{ "data": {"theme":"dark"}, "updatedAt": 1700000000 }"#,
	)
	.expect("write legacy sync envelope");

	let Store =
		Store::Open(&Path, Options::New("sync-userdata")).expect("open store");

	let Loaded = Store.Load().expect("load legacy sync envelope");

	assert!(Loaded.Migrated);

	assert_eq!(Loaded.Record.Version, 1);

	assert_eq!(
		Loaded.Record.Entries.get("data"),

		Some(&json!({"theme":"dark"}))
	);

	assert_eq!(
		Loaded.Record.Entries.get("updatedAt"),

		Some(&json!(1700000000))
	);

	let Next = Entries(&[
		("data", json!({"theme":"light"})),

		("updatedAt", json!(1700000001u64)),
	]);

	Store.Save(&Next).expect("save typed sync record");

	let Raw:Value =
		serde_json::from_str(&fs::read_to_string(&Path).expect("read saved"))
			.expect("parse saved");

	assert_eq!(Raw.get("format").and_then(Value::as_str), Some(Format));

	assert_eq!(
		Raw.get("schema").and_then(Value::as_str),

		Some("sync-userdata")
	);

	assert_eq!(
		Raw.get("entries").and_then(|Entries| Entries.get("data")),

		Some(&json!({"theme":"light"}))
	);

	let Invalid_Stamp = Parent.join("invalid-stamp.json");

	fs::write(&Invalid_Stamp, r#"{ "data": {}, "updatedAt": -1 }"#)
		.expect("write invalid sync envelope");

	let Invalid_Stamp_Store =
		Store::Open(&Invalid_Stamp, Options::New("sync-userdata"))
			.expect("open invalid stamp store");

	assert!(matches!(
		Invalid_Stamp_Store.Load(),

		Err(Error::Validation { .. })
	));

	let Invalid_Data =
		Entries(&[("data", json!("not-an-object")), ("updatedAt", json!(1))]);

	assert!(matches!(Store.Save(&Invalid_Data), Err(Error::Validation { .. })));

	let _ = fs::remove_dir_all(&Parent);
}

#[test]
fn Run_Atomic_Read_Modify_Write_And_Report_Changes() {

	let _Guard =
		Test_Lock.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Path = Temp_Path("modify");

	let Parent = Path.parent().expect("temp parent").to_path_buf();

	fs::create_dir_all(&Parent).expect("create temp directory");

	let Store = Store::Open(&Path, Options::New("recently-opened"))
		.expect("open store");

	let mut Receiver = Store.Subscribe();

	Store
		.Save(&Entries(&[("workspaces", json!([])), ("files", json!([]))]))
		.expect("seed record");

	while Receiver.try_recv().is_ok() {}

	let Modified = Store
		.Modify(|Entries| {
			let Workspaces = Entries
				.get_mut("workspaces")
				.and_then(Value::as_array_mut)
				.expect("workspaces array");

			Workspaces.push(json!("/workspace"));

			(Workspaces.len(), true)
		})
		.expect("modify record");

	assert_eq!(Modified.Value, 1);

	assert!(Modified.Written);

	let Event = Receiver.try_recv().expect("modify change event");

	assert!(matches!(
		&Event.Kind,

		Kind::Set { Key, New, .. }
			if Key.as_str() == "workspaces" && *New == json!(["/workspace"])
	));

	let Unchanged = Store
		.Modify(|_Entries| ("unchanged", false))
		.expect("unchanged modify");

	assert_eq!(Unchanged.Value, "unchanged");

	assert!(!Unchanged.Written);

	assert!(
		Receiver.try_recv().is_err(),

		"an unchanged mutation must not emit a change event"
	);

	let Reloaded = Store.Load().expect("reload modified record");

	assert_eq!(
		Reloaded.Record.Entries.get("workspaces"),

		Some(&json!(["/workspace"]))
	);

	let _ = fs::remove_dir_all(&Parent);
}

#[test]
fn Keep_Every_Update_Under_Concurrent_Modify() {

	let _Guard =
		Test_Lock.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Path = Temp_Path("modify-concurrent");

	let Parent = Path.parent().expect("temp parent").to_path_buf();

	fs::create_dir_all(&Parent).expect("create temp directory");

	let Store = Store::Open(&Path, Options::New("recently-opened"))
		.expect("open store");

	Store
		.Save(&Entries(&[("workspaces", json!([])), ("files", json!([]))]))
		.expect("seed record");

	let mut Handles = Vec::new();

	for Index in 0..8u32 {
		let Clone = Store.clone();

		Handles.push(std::thread::spawn(move || {
			for Step in 0..10u32 {
				Clone
					.Modify(|Entries| {
						if let Some(Array) = Entries
							.get_mut("workspaces")
							.and_then(Value::as_array_mut)

						{
							Array.push(json!(format!("{Index}-{Step}")));
						}

						((), true)
					})
					.expect("concurrent modify");
			}
		}));
	}

	for Handle in Handles {
		Handle.join().expect("join modifier");
	}

	let Loaded = Store.Load().expect("load concurrent record");

	assert_eq!(
		Loaded
			.Record
			.Entries
			.get("workspaces")
			.and_then(Value::as_array)
			.map(Vec::len),

		Some(80)
	);

	let _ = fs::remove_dir_all(&Parent);
}

#[test]
fn Start_Empty_And_Leave_Record_On_Validation_Error() {

	let _Guard =
		Test_Lock.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Path = Temp_Path("modify-missing");

	let Parent = Path.parent().expect("temp parent").to_path_buf();

	fs::create_dir_all(&Parent).expect("create temp directory");

	let Store = Store::Open(&Path, Options::New("recently-opened"))
		.expect("open store");

	let Created = Store
		.Modify(|Entries| {
			assert!(Entries.is_empty());

			Entries.insert("workspaces".to_string(), json!([]));

			Entries.insert("files".to_string(), json!([]));

			(42, true)
		})
		.expect("modify missing record");

	assert_eq!(Created.Value, 42);

	assert!(Created.Written);

	let Rejected = Store.Modify(|Entries| {
		Entries.insert("workspaces".to_string(), json!("not-an-array"));

		((), true)
	});

	assert!(matches!(Rejected, Err(Error::Validation { .. })));

	let Loaded = Store.Load().expect("load after rejected modify");

	assert_eq!(Loaded.Record.Entries.get("workspaces"), Some(&json!([])));

	let _ = fs::remove_dir_all(&Parent);
}

#[test]
fn Migrate_UI_State_Schema_From_Version_One_To_Two() {

	let _Guard =
		Test_Lock.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Path = Temp_Path("ui-state");

	let Parent = Path.parent().expect("temp parent").to_path_buf();

	fs::create_dir_all(&Parent).expect("create temp directory");

	fs::write(
		&Path,

		serde_json::to_string(&json!({
			"entries": { "workbench.panel.height": 300 },
			"format": Format,
			"schema": "ui-state",
			"updated": 0,
			"version": 1,
		}))
		.expect("encode version one record"),
	)
	.expect("write version one record");

	let Store =
		Store::Open(&Path, Options::New("ui-state")).expect("open store");

	let Loaded = Store.Load().expect("load ui-state record");

	assert!(Loaded.Migrated);

	assert_eq!(Loaded.Record.Version, 2);

	assert_eq!(
		Loaded.Record.Entries.get("$land.schemaVersion"),

		Some(&json!(2))
	);

	assert_eq!(
		Loaded.Record.Entries.get("workbench.panel.height"),

		Some(&json!(300))
	);

	let Invalid_Marker = Parent.join("invalid-marker.json");

	fs::write(
		&Invalid_Marker,

		serde_json::to_string(&json!({
			"entries": { "$land.schemaVersion": 1 },
			"format": Format,
			"schema": "ui-state",
			"updated": 0,
			"version": 2,
		}))
		.expect("encode invalid marker record"),
	)
	.expect("write invalid marker record");

	let Invalid_Marker_Store =
		Store::Open(&Invalid_Marker, Options::New("ui-state"))
			.expect("open invalid marker store");

	assert!(matches!(
		Invalid_Marker_Store.Load(),

		Err(Error::Validation { .. })
	));

	let _ = fs::remove_dir_all(&Parent);
}

fn Temp_Path(Name:&str) -> PathBuf {

	static Next:AtomicU64 = AtomicU64::new(0);

	let ID = Next.fetch_add(1, Ordering::Relaxed);

	let Directory = std::env::temp_dir().join(format!(
		"land-hosted-persistence-{Name}-{}-{ID}",

		std::process::id()
	));

	Directory.join("record.json")
}

fn Entries(Pairs:&[(&str, Value)]) -> BBTreeMap<String, Value> {

	Pairs
		.iter()
		.map(|(Key, Value)| ((*Key).to_string(), Value.clone()))
		.collect()
}

use std::{
	fs,
	path::PathBuf,
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicU64, Ordering},
	},
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::{Value, json};

use super::{
	Change::Kind,
	Codec,
	Error::Error,
	Options::Options,
	Record::{CurrentVersion, Format},
	Schema_Registry,
	Store::Store,
};

/// Contract law rows: schema codec round-trip, undeclared-schema absence and
/// the closed status family.
#[test]
fn Emit_Held_Law_Rows_For_Codec_Round_Trip_And_Schema_Absence() {

	let Schema = Schema_Registry::Resolve("sync-userdata");

	let Valid = Entries(&[("data", json!({"theme":"dark"})), ("updatedAt", json!(10))]);

	let Text = Codec::Encode(Schema, &Valid).expect("encode entries");

	let Decoded = Codec::Decode(Schema, &Text).expect("decode entries");

	let mut Rows = Carrier::Contract_Law_Rows();

	Rows.push(Carrier::Verify_Round_Trip(Valid, Decoded, "schema codec round-trip preserves entries"));

	Rows.push(Carrier::Verify_Absence(Schema_Registry::Find("undeclared").map(|Each| Each.Identifier), "undeclared schema is absent"));

	assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
}

