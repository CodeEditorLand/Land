//! # Tabular::Storage::Open::Access::Write_Db: Write_Db

pub mod ImplDeref;

pub mod ImplDerefMut;

pub mod ImplDrop;

/// The writer handle `Write` returns.
///
/// Dereferences to the redb `Database`; the only thing it adds is removing the
/// store from the in-process open set when dropped.
pub struct Struct {

	pub(in crate::Storage::Open) Inner:Database,

	pub(in crate::Storage::Open) Key:PathBuf,
}

use std::{
	collections::HashSet,
	ops::Deref,
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};

use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};
