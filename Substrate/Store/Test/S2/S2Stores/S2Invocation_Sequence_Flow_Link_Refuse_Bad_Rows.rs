//! # LibraryStore::Test::S2Stores::S2Invocation_Sequence_Flow_Link_Refuse_Bad_Rows: S2Invocation Sequence Flow Link Refuse Bad Rows
//!
//! ## Contract
//!
//! - `Fn` pins the `S2Invocation_Sequence_Flow_Link_Refuse_Bad_Rows` case as
//!   authored.

#[test]
fn Fn() {

	let mut Each = S2::Family::Invocation::Defaults().remove(0);

	Each.Shape.clear();

	assert!(S2::Family::Invocation::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Family::Sequence::Defaults().remove(0);

	Each.Path = String::from("1000000000000000>zz");

	Each.Digest = S2::Family::Sequence::Digest_For::Fn(&Each);

	assert!(S2::Family::Sequence::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Family::Flow::Defaults().remove(0);

	Each.Element.clear();

	assert!(S2::Family::Flow::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Family::Link::Defaults().remove(0);

	Each.Kind = String::from("Snippet");

	Each.Digest = S2::Family::Link::Digest_For::Fn(&Each);

	assert!(S2::Family::Link::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2::Family::Link::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(S2::Family::Link::Validate(Path::new(""), &Each).is_err());
}

use std::path::Path;

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
