//! # LibraryStore::Test::Query::Support::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

pub fn Fn(Element: &str, Kind: &str, Digest: &str) -> Published {
	Published {
		At: format!("Element/{Element}/Target/{Kind}"),

		Digest: Digest.to_string(),

		Element: Element.to_string(),

		Kind: Kind.to_string(),

		Variant: String::new(),
	}
}

use std::sync::atomic::{AtomicUsize, Ordering};

use salsa::Setter;
use LibraryStore::{
	Inventory::Query::{Artefact, Cfg, Database, Table},
	Runtime::Publish::Published::PublishPublished as Published,
};
