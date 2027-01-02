//! # Hosted::FactScan::Metrics: process-local shared snapshot of the latest fact scan
//!
//! ## Contract
//!
//! - `Counters`: process-local holder of the latest completed scan's typed
//!   `Stats::FactScanStatsRow`; clones share nothing.
//! - `Record(&Stats::FactScanStatsRow)`: replace the shared snapshot with one
//!   completed scan's statistics (last writer wins).
//! - `Snapshot() -> Option<Stats::FactScanStatsRow>`: clone the latest recorded
//!   scan, or `None` when no scan has recorded statistics in this process.
//! - `Clear()`: forget the recorded snapshot.
//! - `Shared() -> &'static Counters`: the one process-global instance the Rest
//!   fact scan records into and
//!   `Maintain::Performance::Metrics::Sample::Process::Fn` reads when no
//!   explicit scan statistics are supplied.
//! - `MUST` recover a poisoned lock through `Hosted::Poison::Recover` and never
//!   panic.
//!
//! ## Limits
//!
//! - Process-local and last-write-wins: not persisted and not shared across
//!   processes; observability only and never changes scan or cache content.

use std::sync::{Mutex, OnceLock};

/// Process-local holder of the latest fact scan statistics.
#[derive(Default)]
pub struct Counters {
	Latest: Mutex<Option<super::Stats::FactScanStatsRow>>,
}

impl Counters {
	/// Replace the shared snapshot with one completed scan's statistics.
	pub fn Record(&self, Stats: &super::Stats::FactScanStatsRow) {
		*self.Latest.lock().unwrap_or_else(crate::Poison::Recover::Fn) =
			Some(Stats.clone());
	}

	/// Clone the latest recorded scan statistics, when any scan recorded them.
	pub fn Snapshot(&self) -> Option<super::Stats::FactScanStatsRow> {
		self.Latest.lock().unwrap_or_else(crate::Poison::Recover::Fn).clone()
	}

	/// Forget the recorded snapshot.
	pub fn Clear(&self) {
		*self.Latest.lock().unwrap_or_else(crate::Poison::Recover::Fn) = None;
	}
}

/// The one process-global fact-scan metrics holder.
pub fn Shared() -> &'static Counters {
	static Instance: OnceLock<Counters> = OnceLock::new();

	Instance.get_or_init(Counters::default)
}

#[cfg(test)]
mod Test {
	use super::{Counters, Shared};

	#[test]
	fn Keep_Last_Snapshot_And_Clear_To_Absence() {
		let Metrics = Counters::default();

		assert!(Metrics.Snapshot().is_none());

		let First_Record = super::super::Stats::FactScanStatsRow {
			Files: 1,

			Index_Misses: 3,

			..Default::default()
		};

		Metrics.Record(&First_Record);

		let First = Metrics.Snapshot().expect("snapshot");

		assert_eq!(First.Files, First_Record.Files);

		assert_eq!(First.Index_Misses, First_Record.Index_Misses);

		let Second_Record = super::super::Stats::FactScanStatsRow {
			Files: 2,
			..Default::default()
		};

		Metrics.Record(&Second_Record);

		assert_eq!(
			Metrics.Snapshot().expect("snapshot").Files,
			Second_Record.Files
		);

		Metrics.Clear();

		assert!(Metrics.Snapshot().is_none());
	}

	#[test]
	fn Expose_One_Process_Global_Instance() {
		assert!(std::ptr::eq(Shared(), Shared()));
	}
}
