//! # Pulse::Carrier: canonical Container rows for spans, captured entries, watch patterns and the ring
//!
//! ## Contract
//!
//! - `SpanKind`, `WatchKind` and `CaptureRingKind` are the canonical Container
//!   subjects owned by `Span`, `Record::Watch` and `Capture::Ring`; the
//!   `*Kind`/`*Row` aliases here re-export them without a parallel body copy.
//! - `EntryKind`/`EntryRow` alias the one printed-record Container subject
//!   `Evidential::Record::Row::RecordKind`/`Evidential::Record::Row::Row`.
//! - `Span_Range(&SpanRow)` projects caller-supplied ticks onto the canonical
//!   `Carrier::ContainerRange`; `Ring_Capacity(&CaptureRingRow)` projects the
//!   ring capacity as a canonical `ContainerCount` (1 Container = 1 C).
//!
//! ## Limits
//!
//! - Alias and measurement projection only; row bodies and operations live in
//!   `Span`, `Record::Watch`, `Record::Entry` and `Capture::Ring`.

/// Canonical span Kind alias.
pub type SpanKind = crate::Span::SpanKind;

/// Canonical span Container row alias.
pub type SpanRow = crate::Span::PulseSpan;

/// Projects a span row's ticks onto the canonical Container range.
pub fn Span_Range(Span: &SpanRow) -> ::Carrier::ContainerRange {

	::Carrier::ContainerRange::New(
		::Carrier::ContainerCount::New(Span.Body.Start),

		::Carrier::ContainerCount::New(Span.Body.End),
	)
}

/// Canonical captured-entry Kind alias: the one printed-record Container
/// subject.
pub type EntryKind = Evidential::Record::Row::RecordKind;

/// Canonical captured-entry row alias: `Evidential::Record::Row::Row`.
pub type EntryRow = Evidential::Record::Row::Row;

/// Canonical watch pattern Kind alias.
pub type WatchKind = crate::Record::Watch::WatchKind;

/// Canonical watch pattern Container row alias.
pub type WatchRow = crate::Record::Watch::RecordWatch;

/// Canonical bounded ring Kind alias.
pub type CaptureRingKind = crate::Capture::Ring::CaptureRingKind;

/// Canonical bounded ring Container row alias.
pub type CaptureRingRow = crate::Capture::Ring::CaptureRing;

/// Capacity of a ring row as a canonical Container count (1 Container = 1 C).
pub fn Ring_Capacity(Ring: &CaptureRingRow) -> ::Carrier::ContainerCount {

	::Carrier::ContainerCount::New(Ring.Body.Capacity as u64)
}
