//! # Reactive::Carrier: canonical Container rows and range projection for schedule times
//!
//! ## Contract
//!
//! - `ScheduleKind` is the canonical Container subject for one schedule time;
//!   `ScheduleRow = Carrier::Container<ScheduleKind>`.
//! - `Schedule_From(At)` parses the interval through `Interval::Fn`;
//!   `Schedule_Range(At)` projects the interval seconds onto
//!   `Carrier::ContainerRange` (Start 0, End seconds).
//!
//! ## Limits
//!
//! - Row projection only; calendar arithmetic and due comparison stay in the
//!   existing modules.

/// Typed body of one schedule row.
pub mod ScheduleBody {
	/// One schedule row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierScheduleBody {
		/// Schedule time expression.
		pub At: String,

		/// Parsed interval seconds, when the expression carries `Every:`.
		pub Interval: Option<i64>,

		/// Producing verb or binary.
		pub Provenance: String,
	}
}

/// Validates one schedule row body.
pub fn Validate_Schedule(
	Body: &ScheduleBody::CarrierScheduleBody,
) -> Result<(), String> {

	if Body.At.trim().is_empty() {
		return Err(String::from("schedule: expression must not be empty"));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	ScheduleKind,

	"Schedule",

	ScheduleBody::CarrierScheduleBody,

	Validate_Schedule
);

/// Canonical schedule Container row alias.
pub type ScheduleRow = ::Carrier::Container<ScheduleKind>;

/// Projects one schedule expression into its canonical Container row.
pub fn Schedule_From(At: &str) -> ScheduleRow {

	ScheduleKind::Row_Of(
		At.to_string(),

		ScheduleBody::CarrierScheduleBody {
			At: At.to_string(),
			Interval: crate::Schedule::Interval::Fn(At),
			Provenance: String::from("Reactive::Schedule"),
		},
	)
}

/// Projects the interval of a schedule row onto the canonical Container range.
pub fn Schedule_Range(
	Schedule: &ScheduleRow,
) -> Option<::Carrier::ContainerRange> {

	let Seconds = Schedule.Body.Interval?;

	if Seconds < 0 {
		return None;
	}

	Some(::Carrier::ContainerRange::New(
		::Carrier::ContainerCount::Zero(),

		::Carrier::ContainerCount::New(Seconds as u64),
	))
}

/// Whether the schedule row is due at `Now`.
pub fn Schedule_Is_Due(Schedule: &ScheduleRow, Now: &str) -> bool {

	crate::Schedule::Due::Is_Due::Fn(&Schedule.Body.At, Now)
}

use ::Carrier::ContainerRow;
