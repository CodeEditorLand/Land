//! # Tabular::Storage::Open::Access::Write_Db::ImplDerefMut: ImplDerefMut

impl DerefMut for super::AccessWrite_Db {

	fn deref_mut(&mut self) -> &mut Database { &mut self.Inner }
}

use std::{
	ops::{Deref, DerefMut},
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};

use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};
