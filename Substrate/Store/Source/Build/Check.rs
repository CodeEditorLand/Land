//! # LibraryStore::Build::Check: the compiler-like diagnostics pass
//!
//! ## Contract
//!
//! - `Check` rows `{ ID, Subject, Reads, Severity, Message }` MUST name the
//!   registered checks; `Diagnostic` rows record findings of the last `Run`.
//! - `Run::Fn(Store)` MUST evaluate the built-in checks against one snapshot
//!   and replace the diagnostics table; an empty table is a clean pass.
//! - A check without an id or subject MUST be refused at write; a stale rail,
//!   missing Cfg subscription or stale manifest MUST be named as a diagnostic.
//!
//! ## Limits
//!
//! - The store is the symbol table; checks are diagnostics, not a parser or
//!   compiler.
//! - No second diagnostic table; `Run::Fn` replaces the one table.

pub mod Run;

Family! {

	Check,

	Schema: "Land.Knowledge.Check/dev",

	Table: Tabular::Storage::Table::Structure::Fault::Check::Const,

	Title: "Checks",

	Projection: "checks",

	Field {
		ID: String,

		Subject: String,

		Reads: Vec<String>,

		/// `Error` | `Warn`.
		Severity: String,

		Message: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Subject.is_empty() {
			return Err(String::from("a check needs an id and a subject"));
		}

		Ok(())
	},

	Message: "every check names its id, subject, reads, severity and message",
}

pub mod Diagnostic;

pub mod Defaults_Decl;

pub mod Derive;

pub mod Evaluators;

pub mod One;

pub mod Write_Diagnostics;

pub mod Read_Diagnostics;

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};

use serde::{Deserialize, Serialize};

use Tabular::Storage::Table;
