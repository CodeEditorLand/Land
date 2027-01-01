//! # Composite::Vocabulary::Catalogue::Division: Division

/// One Composite Division.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CatalogueDivision {

	Survey,

	Notation,

	Archive,

	Reason,

	Formation,

	Fabrication,

	Motion,

	Continuity,

	Exchange,

	Custody,

	Interaction,

	Evidence,
}

pub mod Addresses;

pub mod All;

pub mod Find;

pub mod From_Number;

pub mod Has_Operation;

pub mod Name;

pub mod Number;

pub mod Operations;

pub mod Valid_Operation;
