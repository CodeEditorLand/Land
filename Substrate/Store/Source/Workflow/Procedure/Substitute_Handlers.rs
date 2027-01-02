//! # LibraryStore::Workflow::Procedure::Substitute_Handlers: the hooks the substitute runner wires: every non-retire hook of `Procedure/Substitute`, in port order

/// The hooks the substitute runner wires: every non-retire hook of
/// `Procedure/Substitute`, in port order. `retire` is terminal and has no
/// handler.
pub const Const: &[&str] =
	&["resolve", "contract", "lower", "wire", "verify", "settle"];

use super::*;
