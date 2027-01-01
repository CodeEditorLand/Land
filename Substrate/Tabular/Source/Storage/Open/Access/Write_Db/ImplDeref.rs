//! # Tabular::Storage::Open::Access::Write_Db::ImplDeref: ImplDeref

impl Deref for super::AccessWrite_Db {

	type Target = Database;

	fn deref(&self) -> &Database { &self.Inner }
}

use std::{
	ops::Deref,
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};

use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};

use crate::Storage::Open::Access::Write_Db::AccessWrite_Db as Write_Db;
