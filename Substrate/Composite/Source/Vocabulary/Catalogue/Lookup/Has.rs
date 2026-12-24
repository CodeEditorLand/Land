//! # Composite::Vocabulary::Catalogue::Lookup::Has: Has

use crate::Vocabulary::Catalogue::Division::Enum as Division;
use crate::Vocabulary::Catalogue::Lookup::Resolve::Fn as Resolve;
use crate::Vocabulary::Catalogue::Lookup::Address::Fn as Address;

/// Whether a `Division/Operation` address exists.
pub fn Fn(Address:&str) -> bool { Resolve(Address).is_some() }
