//! # Eliminate::Transform::Analyze::Safe::Check::QuietCheck: the visitor that refuses a write or shadow

/// The visitor that refuses a statement that writes or shadows a free name.
pub(in crate::Transform::Analyze::Safe) struct CheckQuietCheck<'a> {
	/// The free names to protect.
	pub(in crate::Transform::Analyze::Safe) Names: &'a [String],

	/// True while no statement touched a protected name.
	pub(in crate::Transform::Analyze::Safe) Quiet: bool,
}

#[path = "QuietCheck/Visit.rs"]
mod Visit;
