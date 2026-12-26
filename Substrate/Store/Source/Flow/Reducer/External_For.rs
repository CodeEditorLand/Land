//! # LibraryStore::Flow::Reducer::External_For

/// The handler registered for `ID`, when an Element registered one.
pub(super) fn Fn(ID:&str) -> Option<External::Type> {

	(match Registered::Const
		.get_or_init(|| std::sync::Mutex::new(Vec::new()))
		.lock()
	{
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	})
	.iter()
	.find(|(Known, _)| Known == ID)
	.map(|(_, Handler)| *Handler)
}

use super::*;
