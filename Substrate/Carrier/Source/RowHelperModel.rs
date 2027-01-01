//! # Carrier::RowHelperModel: blanket row helper trait for every Kind subject
//!
//! ## Contract
//!
//! - `ContainerRow` is a blanket trait implemented for every `Kind` subject:
//!   `Row_Of(NoticeID, Body)` builds one canonical `Container<Self>` from
//!   identity and body with default slot rows (equivalent to
//!   `Container::From_Body`), `Row_Count(Rows)` counts rows as Containers (1
//!   row = 1 C), and `Row_Is_Empty(Rows)` answers empty row sets.
//! - Downstream crates need no per-crate `*_From` free functions or inherent
//!   impls on foreign `Container<LocalKind>` aliases: call
//!   `LocalKind::Row_Of(...)` through this one trait.
//!
//! ## Limits
//!
//! - Pure row construction and counting only; slot overrides use
//!   `Container::From_Parts` and domain validation stays in the Kind `Validate`
//!   hook.

/// Blanket row helper trait for every Kind subject.
pub trait ContainerRow: Kind {

	/// Builds one canonical Container row from identity and body with default
	/// slot rows.
	fn Row_Of(NoticeID: String, Body: Self::Body) -> Container<Self>
	where
		Self: Sized,

		Self::Body: Clone,

		Self::Status: Default,

		Self::Authority: Default,

		Self::Rule: Default,

		Self::Origin: Default,

		Self::Measure: Default,

		Self::Context: Default,

		Self::Link: Default,

		Self::Ability: Default,

		Self::View: Default,

		Self::Store: Default,

		Self::Layout: Default,

		Self::Wire: Default,

		Self::Shape: Default,

		Self::Channel: Default,

		Self::Facets: Default, {
		Container::<Self>::From_Body(NoticeID, Body)
	}

	/// Counts rows as Containers (1 row = 1 C).
	fn Row_Count(Rows: &[Container<Self>]) -> ContainerCount
	where
		Self: Sized, {
		ContainerCount::New(Rows.len() as u64)
	}

	/// Whether the row slice is empty.
	fn Row_Is_Empty(Rows: &[Container<Self>]) -> bool
	where
		Self: Sized, {
		Rows.is_empty()
	}
}

impl<Subject: Kind> ContainerRow for Subject {}

use crate::{Container, ContainerCount, Kind};
