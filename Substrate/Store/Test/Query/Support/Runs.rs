//! # LibraryStore::Test::Query::Support::Runs: RUNS fixture
//!
//! ## Contract
//!
//! - `Const` provides the `RUNS` fixture.

pub static Const:AtomicUsize = AtomicUsize::new(0);

use std::sync::atomic::{AtomicUsize, Ordering};
use salsa::Setter;
use LibraryStore::Runtime::Publish::Published::Struct as Published;
use LibraryStore::Inventory::Query::{Artefact, Cfg, Database, Table};
