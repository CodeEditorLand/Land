//! # LibraryStore::Workflow::Procedure::Dispatch: run a procedure target: a procedure is not a reducer - it runs outside any transaction and opens its own via `Family::Txn`

/// Run a procedure target: a procedure is not a reducer - it runs outside any
/// transaction and opens its own via `Family::Txn`. Refuses to run inside an
/// active transaction (a reducer cannot call a procedure).
pub fn Fn(Store: &std::path::Path, Target: &str) -> Result<String, String> {
	if crate::Foundation::Family::In_Txn::Fn() {
		return Err(format!(
			"procedure `{Target}` cannot run inside a transaction"
		));
	}

	crate::Foundation::Family::Txn::Fn(Store, || {
		crate::Flow::Reducer::Run(Store, Target)
	})
}

use super::*;
