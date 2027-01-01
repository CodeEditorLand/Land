//! # Tabular::Storage::Open::Access::Write_Db::ImplDrop: ImplDrop

impl Drop for super::AccessWrite_Db {

	fn drop(&mut self) {
		if let Ok(mut Set) = Open_Set().lock() {
			Set.remove(&self.Key);
		}
	}
}

use std::{
	ops::Deref,
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};

use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};

use crate::Storage::Open::{
	Access::Write_Db::AccessWrite_Db as Write_Db,
	Lock::Open_Set::Fn as Open_Set,
};
