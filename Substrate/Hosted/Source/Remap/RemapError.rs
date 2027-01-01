//! # Hosted::Remap::RemapError: typed deterministic remap failures
//!
//! ## Contract
//!
//! - `Collision` carries the deterministic minimum collision witness.
//! - `Refused` carries a structural refusal and repair hint.
//! - `Project` carries the descriptor's typed projection failure.
//! - `DestinationOutOfBounds`, `NonFiniteSource`, `InvalidPlan` and
//!   `PolicyNotSupported` name the remaining closed failure classes.
//! - No variant is chosen by first parallel completion; callers minimize the
//!   total order before returning.
//!
//! ## Limits
//!
//! - No boundary error code is assigned here; wire callers map through
//!   `Hosted::ErrorTaxonomy` or `Hosted::Diagnostic`.

/// A typed remap failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RemapError<K1, K2> {

	/// Two sources reached one destination.
	Collision(Collision<K1, K2>),

	/// A structural proof or policy was refused.
	Refused(Refusal),

	/// A descriptor could not project one key.
	Project(ProjectError),

	/// A destination key lies outside its bounded domain.
	DestinationOutOfBounds {
		/// The rejected destination key.
		Destination:K2,

		/// The destination domain length.
		Length:usize,
	},

	/// A source value is not finite for rekeying.
	NonFiniteSource,

	/// The caller supplied an invalid plan.
	InvalidPlan(&'static str),

	/// The selected policy is not supported by this mechanism.
	PolicyNotSupported(&'static str),
}

impl<K1:fmt::Debug, K2:fmt::Debug> fmt::Display for RemapError<K1, K2> {

	fn fmt(&self, Formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Collision(Collision) => {
				write!(
					Formatter,

					"destination {:?} collides: {:?} and {:?}",

					Collision.Destination,

					Collision.FirstSource,

					Collision.SecondSource
				)
			},

			Self::Refused(Refusal) => {
				write!(
					Formatter,

					"remap refused: {:?} (repair {:?})",

					Refusal.Reason, Refusal.Repair
				)
			},

			Self::Project(Error) => {
				write!(Formatter, "remap projection failed: {Error}")
			},

			Self::DestinationOutOfBounds { Destination, Length } => {
				write!(
					Formatter,

					"destination {:?} out of bounds (length {Length})",

					Destination
				)
			},

			Self::NonFiniteSource => {
				Formatter.write_str("remap source is not finite")
			},

			Self::InvalidPlan(Reason) => {
				write!(Formatter, "invalid remap plan: {Reason}")
			},

			Self::PolicyNotSupported(Reason) => {
				write!(Formatter, "remap policy not supported: {Reason}")
			},
		}
	}
}

impl<K1:fmt::Debug, K2:fmt::Debug> std::error::Error for RemapError<K1, K2> {}

use std::fmt;

use super::{
	Collision::Collision,
	ProjectError::ProjectError,
	Refusal::Refusal,
};
