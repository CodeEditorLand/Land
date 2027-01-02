//! # Hosted::ExtensionCompatibility::Answer::Compatibility: the typed compatibility answer

/// The typed compatibility answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Enum {
	/// Every evaluated rule accepted the extension.
	Compatible,

	/// One or more rules refused the extension, with concrete reasons.
	Refused(Vec<Refusal>),
}

pub mod Combine;

pub mod Is_Compatible;

pub mod Refuse;

pub mod Refusals;

use super::Refusal::Enum as Refusal;
