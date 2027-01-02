//! # LibraryStore::Flow::Reducer::Run_In_Context: run `ID` with `Context` as the current invocation context

/// Run `ID` with `Context` as the current invocation context.
pub fn Fn(
	Store: &Path,

	ID: &str,

	Context: &Operational::Context::Type::OperationalContextRow,
) -> Result<String, String> {
	Operational::Context::With::Fn(Context.clone(), || Run(Store, ID))
}

use super::*;
