//! # Eliminate::Transform::Analyze::Safe::Check::MentionCheck: the visitor that notices any mention

/// The visitor that notices any mention of a protected name.
pub(in crate::Transform::Analyze::Safe) struct CheckMentionCheck<'a> {
	/// The names to look for.
	pub(in crate::Transform::Analyze::Safe) Names: &'a [String],

	/// True once one is mentioned.
	pub(in crate::Transform::Analyze::Safe) Used: bool,
}

#[path = "MentionCheck/Visit.rs"]
mod Visit;
