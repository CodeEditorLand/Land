//! # LibraryStore::Flow::Reducer::Run_In_Context

use super::*;

/// Run `ID` with `Context` as the current invocation context.
pub fn Fn(
	Store:&Path,

	ID:&str,

	Context:&Operational::Context::Type::Struct,
) -> Result<String, String> {
	Operational::Context::With::Fn(Context.clone(), || Run(Store, ID))
}
