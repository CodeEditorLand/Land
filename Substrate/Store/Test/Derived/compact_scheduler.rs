//! # LibraryStore::Test::Derived::compact_scheduler: thresholds, no-op avoidance and why-compacted metrics
//!
//! ## Contract
//!
//! - `Evaluate::Fn` reports `Reason::Absent` for an absent store without
//!   creating it, and `Schedule::Fn` reports `Reason::Absent` without writing.
//! - A database with reclaimable free pages below the policy floor, ratio floor
//!   or write amplification cap is skipped with the matching `Reason`, leaves
//!   the file unchanged and keeps its rows; freed pages stay in-file for redb
//!   reuse.
//! - A permissive policy compacts the database, preserves every row, reports
//!   `Compacted` with reclaimed bytes and shrinks the file.
//! - A repeated schedule on the compacted database does not compact again; a
//!   redb no-progress result is remembered for the same measured usage and the
//!   next schedule reports `Unchanged_Since_No_Op`.
//! - `Metrics::Last`, `Metrics::Snapshot().Line()` and
//!   `Hosted::Cache::Metrics::Shared().Snapshot()` count the evaluations,
//!   skips, compactions and reclaimed bytes and name the last verdict per
//!   database.
//!
//! ## Limits
//!
//! - Scratch stores only; the metrics registry is process-local, so aggregate
//!   assertions use monotonic before/after comparisons and per-path outcomes.

fn Make(Index: usize) -> Row::DerivedRowType {
	Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::DecisionPolicy,

		Key: format!("Row/{Index:03}"),

		Values: vec![
			Column::DerivedColumn {
				Name: String::from("Kind"),

				Value: Value::DerivedValueEnum::Text(String::from(
					"OperationClass",
				)),
			},
			Column::DerivedColumn {
				Name: String::from("Key"),

				Value: Value::DerivedValueEnum::Text(format!("Row/{Index:03}")),
			},
			Column::DerivedColumn {
				Name: String::from("Value"),

				Value: Value::DerivedValueEnum::Text(format!(
					"TimeoutMs={Index:04}{}",
					"x".repeat(1024)
				)),
			},
			Column::DerivedColumn {
				Name: String::from("Reason"),

				Value: Value::DerivedValueEnum::Text(String::from("sample")),
			},
		],

		Provenance: String::from("Test.Derived"),

		Source_Digest: String::new(),
	}
}

#[test]
fn Fn() {
	let Store =
		crate::Support::Shared::Scratch::Fn("derived-compact-scheduler");

	let Many: Vec<Row::DerivedRowType> = (0..64).map(Make).collect();

	Publish::Fn(&Store, &Many).expect("publishes many");

	let Few = vec![Make(100), Make(101)];

	Replace::Fn(&Store, Kind::DerivedKindEnum::DecisionPolicy, &Few)
		.expect("replaces");

	let Usage = Compact::Measure::Fn(&Store).expect("measures");

	assert!(
		Usage.Reclaimable_Bytes > 0,
		"reclaimable bytes {} file {} allocated {}",
		Usage.Reclaimable_Bytes,
		Usage.File_Bytes,
		Usage.Allocated_Bytes
	);

	assert!(Usage.Allocated_Bytes > 0);

	assert!(Usage.Free_Basis_Points.is_some());

	assert!(Usage.Write_Amplification_Basis_Points.is_some());

	assert!(Usage.Line().contains("reclaimable_bytes="));

	// 1. An absent store is reported and never created.
	let Absent =
		crate::Support::Shared::Scratch::Fn("derived-compact-scheduler-absent");

	let Absent_Decision =
		Compact::Evaluate::Fn(&Absent, &Compact::Policy::Default())
			.expect("evaluates absent");

	assert_eq!(Absent_Decision.Reason, Reason::Absent);

	assert!(!Absent_Decision.Compact);

	let Absent_Outcome = Compact::Schedule::Fn(
		&Absent,
		"shard-absent",
		&Compact::Policy::Default(),
	)
	.expect("schedules absent");

	assert_eq!(Absent_Outcome.Reason, Reason::Absent);

	assert!(!Absent_Outcome.Compacted);

	assert_eq!(Absent_Outcome.Reclaimed_Bytes, 0);

	assert!(!Absent.is_file());

	assert!(Compact::Fn(&Absent).is_err());

	// 2. Every threshold names its skip reason.
	let Default_Policy = Compact::Policy::Default();

	let Default_Decision = Compact::Evaluate::Fn(&Store, &Default_Policy)
		.expect("evaluates default");

	assert!(!Default_Decision.Compact);

	assert_eq!(Default_Decision.Reason, Reason::Below_Reclaimable_Threshold);

	let Ratio_Policy = Compact::Policy::CompactPolicy {
		Minimum_Reclaimable_Bytes: 1,

		Minimum_Free_Basis_Points: 10_000,

		Maximum_Write_Amplification_Basis_Points: u32::MAX,
	};

	assert_eq!(
		Compact::Evaluate::Fn(&Store, &Ratio_Policy)
			.expect("evaluates ratio")
			.Reason,
		Reason::Below_Free_Page_Ratio
	);

	let Amplification_Policy = Compact::Policy::CompactPolicy {
		Minimum_Reclaimable_Bytes: 1,

		Minimum_Free_Basis_Points: 1,

		Maximum_Write_Amplification_Basis_Points: 0,
	};

	assert_eq!(
		Compact::Evaluate::Fn(&Store, &Amplification_Policy)
			.expect("evaluates amplification")
			.Reason,
		Reason::Write_Amplification_Too_High
	);

	// 3. A threshold skip leaves the file and rows untouched and is counted.
	let Hosted_Before = Hosted::Cache::Metrics::Shared().Snapshot();

	let Store_Before = Compact::Metrics::Snapshot();

	let File_Before = std::fs::metadata(&Store).expect("metadata").len();

	let Skipped =
		Compact::Schedule::Fn(&Store, "derived-skip", &Default_Policy)
			.expect("skips");

	assert_eq!(Skipped.Reason, Reason::Below_Reclaimable_Threshold);

	assert!(!Skipped.Compacted);

	assert_eq!(Skipped.Reclaimed_Bytes, 0);

	assert_eq!(Skipped.Label, "derived-skip");

	assert!(Skipped.Line().contains("reason=below_reclaimable_threshold"));

	assert_eq!(std::fs::metadata(&Store).expect("metadata").len(), File_Before);

	assert_eq!(
		Read::Fn(&Store, Kind::DerivedKindEnum::DecisionPolicy).expect("reads"),
		Few
	);

	assert_eq!(Compact::Metrics::Last(&Store), Some(Skipped));

	let Store_Skipped = Compact::Metrics::Snapshot();

	assert!(Store_Skipped.Evaluations > Store_Before.Evaluations);

	assert!(Store_Skipped.Skipped > Store_Before.Skipped);

	assert!(Store_Skipped.Line().contains("skipped="));

	assert!(
		Store_Skipped
			.Last
			.iter()
			.any(|Each| Each.Label.as_str() == "derived-skip")
	);

	let Hosted_Skipped = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(
		Hosted_Skipped.Compaction_Evaluations
			> Hosted_Before.Compaction_Evaluations
	);

	assert!(
		Hosted_Skipped.Compaction_Skipped > Hosted_Before.Compaction_Skipped
	);

	assert!(Hosted_Skipped.Line().contains("compaction_skipped="));

	// 4. A permissive policy compacts, preserves rows and reports reclaimed
	//    bytes.
	let Permissive = Compact::Policy::CompactPolicy {
		Minimum_Reclaimable_Bytes: 1,

		Minimum_Free_Basis_Points: 1,

		Maximum_Write_Amplification_Basis_Points: u32::MAX,
	};

	let Compacted = Compact::Schedule::Fn(&Store, "shard-a", &Permissive)
		.expect("compacts");

	assert!(
		Compacted.Compacted,
		"reason {:?} before {:?} after {:?}",
		Compacted.Reason, Compacted.Before, Compacted.After
	);

	assert_eq!(Compacted.Reason, Reason::Compacted);

	assert!(Compacted.Reclaimed_Bytes > 0);

	assert_eq!(Compacted.Label, "shard-a");

	assert!(Compacted.Line().contains("reason=compacted"));

	assert!(Compacted.Line().contains("label=shard-a"));

	let After = Compacted.After.expect("measured after");

	assert!(After.File_Bytes < Compacted.Before.File_Bytes);

	assert_eq!(
		std::fs::metadata(&Store).expect("metadata").len(),
		After.File_Bytes
	);

	assert_eq!(
		Read::Fn(&Store, Kind::DerivedKindEnum::DecisionPolicy).expect("reads"),
		Few
	);

	assert_eq!(Compact::Metrics::Last(&Store), Some(Compacted.clone()));

	let Hosted_Compacted = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(Hosted_Compacted.Compactions > Hosted_Skipped.Compactions);

	assert!(
		Hosted_Compacted.Compaction_Reclaimed_Bytes
			> Hosted_Skipped.Compaction_Reclaimed_Bytes
	);

	// 5. Repeated scheduling does not compact a compacted database again; a
	// no-progress result is remembered for the same measured usage.
	let Second = Compact::Schedule::Fn(&Store, "shard-a", &Permissive)
		.expect("schedules again");

	assert!(!Second.Compacted);

	assert_eq!(Second.Reclaimed_Bytes, 0);

	let Third = Compact::Schedule::Fn(&Store, "shard-a", &Permissive)
		.expect("schedules third");

	assert!(!Third.Compacted);

	assert_eq!(Third.Reclaimed_Bytes, 0);

	if Second.Reason == Reason::No_Progress {
		assert_eq!(Third.Reason, Reason::Unchanged_Since_No_Op);
	} else {
		assert_eq!(Third.Reason, Second.Reason);
	}

	assert_eq!(
		std::fs::metadata(&Store).expect("metadata").len(),
		After.File_Bytes
	);

	assert_eq!(Compact::Fn(&Store), Ok(false));

	assert_eq!(
		Read::Fn(&Store, Kind::DerivedKindEnum::DecisionPolicy).expect("reads"),
		Few
	);

	// 6. A corrupt database fails evaluation and records Failed metrics.
	let Corrupt = crate::Support::Shared::Scratch::Fn(
		"derived-compact-scheduler-corrupt",
	);

	std::fs::write(&Corrupt, b"not a redb database").expect("corrupt store");

	let Store_Failed_Before = Compact::Metrics::Snapshot().Failed;

	let Hosted_Failed_Before =
		Hosted::Cache::Metrics::Shared().Snapshot().Compaction_Failed;

	assert!(
		Compact::Schedule::Fn(&Corrupt, "corrupt", &Compact::Policy::Default())
			.is_err()
	);

	let Last =
		Compact::Metrics::Last(&Corrupt).expect("failed outcome recorded");

	assert_eq!(Last.Reason, Reason::Failed);

	assert!(!Last.Compacted);

	assert!(Compact::Metrics::Snapshot().Failed > Store_Failed_Before);

	assert!(
		Hosted::Cache::Metrics::Shared().Snapshot().Compaction_Failed
			> Hosted_Failed_Before
	);

	let _ = std::fs::remove_file(&Corrupt);

	let _ = std::fs::remove_file(&Store);
}

use LibraryStore::Derived::{
	Column,
	Compact,
	Compact::Decision::Reason,
	Kind,
	Publish,
	Read,
	Replace,
	Row,
	Value,
};
