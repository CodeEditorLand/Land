//! # Eliminate::Stage::TypeScript::Support: private child modules

#[path = "Analysis.rs"]
pub(super) mod Analysis;

#[path = "Binding.rs"]
pub(super) mod Binding;

#[path = "Edit.rs"]
pub(super) mod Edit;

#[path = "Entry.rs"]
pub(super) mod Entry;

#[path = "Support/Export.rs"]
pub(super) mod Export;

#[path = "Function.rs"]
pub(super) mod Function;

#[path = "Support/Import.rs"]
pub(super) mod Import;

#[path = "Support/Promote.rs"]
pub(super) mod Promote;

#[path = "Support/Return.rs"]
pub(super) mod Return;