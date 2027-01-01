//! # Syntactic::TypeScript::Emit::Module: generator-facing TypeScript module composer
//!
//! ## Contract
//!
//! - `Build(Sections) -> ModelModule`: wraps ordered typed `ModuleSection` rows
//!   in the canonical `Model::Module::New` Container row.
//! - `Fn(Sections) -> Result<String, String>`: builds the module and renders it
//!   through `Machine::Entry::Render_Module::Fn`; `Render(Module)` renders an
//!   already-built module through the same entry. The existing machine owns
//!   parsing, applying typed declarations, validation and the OXC printer; no
//!   second printer exists.
//! - `MUST` compose declarations from `Model::Declare` rows through
//!   `Emit::Section`; only explicit `Section::Text` rows carry authored
//!   headers/comments/separators.
//! - Render-only: the shared write stage gates each changed `.ts` at its real
//!   path, so this entry skips the tsrs gate.
//!
//! ## Limits
//!
//! - Does not write files or build cache keys; callers own the write path and
//!   `Emit::Skip` material.
//! - Does not add a sectionless module shortcut; every module states its
//!   ordered sections.

/// Build one canonical module row from ordered typed sections.
pub fn Build(Sections:Vec<ModuleSection>) -> ModelModule {

	Model::Module::New(Model::Module::Body { Sections })
}

/// Render one module composed from ordered typed sections.
pub fn Fn(Sections:Vec<ModuleSection>) -> Result<String, String> {

	Render(&Build(Sections))
}

/// Render one already-built module through the canonical machine printer.
pub fn Render(Module:&ModelModule) -> Result<String, String> {

	Render_Module(Module)
}

use crate::TypeScript::{
	Machine::Entry::Render_Module::Fn as Render_Module,
	Model::{
		self,
		Module::{ModelModule, Section::ModuleSection},
	},
};
