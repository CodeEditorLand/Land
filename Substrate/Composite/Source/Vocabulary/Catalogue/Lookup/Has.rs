//! # Composite::Vocabulary::Catalogue::Lookup::Has: Has

/// Whether a `Division/Operation` address exists.
pub fn Fn(Address: &str) -> bool { Resolve(Address).is_some() }

use crate::Vocabulary::Catalogue::{
	Division::CatalogueDivision as Division,
	Lookup::{Address::Fn as Address, Resolve::Fn as Resolve},
};
