//! # LibraryStore::Workflow::Procedure::Infer_Handlers

/// The hooks the infer runner wires: every non-retire hook of
/// `Procedure/Infer`, in port order. `retire` is terminal and has no handler.
pub const Const: &[&str] =
	&["scan", "parse", "extract", "lower", "project", "verify", "settle"];

use super::*;
