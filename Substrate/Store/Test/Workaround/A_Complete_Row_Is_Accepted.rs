//! # LibraryStore::Test::Workaround::A_Complete_Row_Is_Accepted: A Complete Row Is Accepted
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Complete_Row_Is_Accepted` case as authored.

#[test]
fn Fn() {

	assert!(Validate(Path::new(""), &Row()).is_ok());
}

use std::path::Path;

use LibraryStore::Workflow::Workaround::{Type, Validate};

use crate::Support::Workflow::Workaround::Row::Fn as Row;
