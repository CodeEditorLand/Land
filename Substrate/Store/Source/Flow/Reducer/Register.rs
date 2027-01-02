//! # LibraryStore::Flow::Reducer::Register: register `Handler` for reducer `ID`

/// Register `Handler` for reducer `ID`. An Element calls this at startup so
/// `Reducer::Run` can dispatch its reducers without this crate depending on
/// the Element.
pub fn Fn(ID: &str, Handler: External::ReducerExternal) {
	let Registry =
		Registered::Const.get_or_init(|| std::sync::Mutex::new(Vec::new()));

	let mut Guard = match Registry.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	match Guard.iter_mut().find(|(Known, _)| Known == ID) {
		Some(Entry) => {
			Entry.1 = Handler;
		},

		None => {
			Guard.push((ID.to_string(), Handler));
		},
	}
}

use super::*;
