//! # Constructive::Requirement::Requirements_Test::Support::StoreLock

pub fn Fn() -> &'static std::sync::Mutex<()> {
	static Lock:std::sync::OnceLock<std::sync::Mutex<()>> =
		std::sync::OnceLock::new();

	Lock.get_or_init(|| std::sync::Mutex::new(()))
}

use std::path::{Path, PathBuf};
use Store::Build::Model;
use crate::Requirement::Declaration::Records::Fn as Records;
use crate::Requirement::Declaration::Table::Spec::Const as Spec;

use crate::Requirement::Requirements_Test::Support::Files::Fn as Files;
