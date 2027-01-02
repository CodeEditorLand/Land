//! # LibraryStore::Workflow::Procedure::Export_Handlers: the hooks the export runner wires: every non-retire hook of `Procedure/Export`, in port order

/// The hooks the export runner wires: every non-retire hook of
/// `Procedure/Export`, in port order. `retire` is terminal and has no handler.
pub const Const: &[&str] = &[
	"resolve", "derive", "compile", "stage", "build", "package", "verify",
	"settle",
];

use super::*;
