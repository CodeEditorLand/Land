//! # Composite::Vocabulary::Catalogue::Division: Division

::Carrier::Define_Closed_Enum!(
	CatalogueDivision,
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
	Evidence
);

pub mod Addresses;

pub mod All;

pub mod Find;

pub mod From_Number;

pub mod Has_Operation;

pub mod Name;

pub mod Number;

pub mod Operations;

pub mod Valid_Operation;
