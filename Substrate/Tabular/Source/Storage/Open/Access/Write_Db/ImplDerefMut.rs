//! # Tabular::Storage::Open::Access::Write_Db::ImplDerefMut: ImplDerefMut

impl DerefMut for super::Struct {

	fn deref_mut(&mut self) -> &mut Database { &mut self.Inner }
}

use std::{
	collections::HashSet,
	ops::{Deref, DerefMut},
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};

use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};
