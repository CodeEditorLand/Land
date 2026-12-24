//! # Tabular::Storage::Open::Access::Write_Db::ImplDrop: ImplDrop

use std::{
	collections::HashSet,
	ops::Deref,
	path::{Path, PathBuf},
	sync::{Mutex, OnceLock},
};
use redb::{Builder, ConcurrencyMode, Database, ReadOnlyDatabase};

use crate::Storage::Open::Access::Write_Db::Struct as Write_Db;
use crate::Storage::Open::Lock::Open_Set::Fn as Open_Set;

impl Drop for super::Struct {
	fn drop(&mut self) {
		if let Ok(mut Set) = Open_Set().lock() {
			Set.remove(&self.Key);
		}
	}
}
