//! # LibraryStore::Test::Query::Support::Row: Row fixture
//!
//! ## Contract
//!
//! - `Fn` provides the `Row` fixture.

use std::sync::atomic::{AtomicUsize, Ordering};
use salsa::Setter;
use LibraryStore::Runtime::Publish::Published::Struct as Published;
use LibraryStore::Inventory::Query::{Artefact, Cfg, Database, Table};

pub fn Fn(Element:&str, Kind:&str, Digest:&str) -> Published {
	Published {
		At:format!("Element/{Element}/Target/{Kind}"),

		Digest:Digest.to_string(),

		Element:Element.to_string(),

		Kind:Kind.to_string(),

		Variant:String::new(),
	}
}
