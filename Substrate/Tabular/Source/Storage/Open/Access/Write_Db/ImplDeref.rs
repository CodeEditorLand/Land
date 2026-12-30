//! # Tabular::Storage::Open::Access::Write_Db::ImplDeref: ImplDeref

impl Deref for super::Struct {

	type Target = Database;

	fn deref(&self) -> &Database { &self.Inner }
}

use std::{
	collections::HashSet,
	ops::Deref,
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};

use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};

use crate::Storage::Open::Access::Write_Db::Struct as Write_Db;
