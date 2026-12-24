//! # LibraryStore::Flow::Reducer::External_For

/// The handler registered for `ID`, when an Element registered one.
pub(super) fn Fn(ID:&str) -> Option<External::Type> {
	let Registry = Registered::Const.get_or_init(|| std::sync::Mutex::new(Vec::new()));

	let Guard = match Registry.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	Guard.iter().find(|(Known, _)| Known == ID).map(|(_, Handler)| *Handler)
}

use super::*;
