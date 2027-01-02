//! # Hosted::Platform::Process::Ownership::Registry::Lock: lock the named lease table, recovering a poisoned guard

/// Locks the table, recovering a poisoned guard.
pub(in crate::Platform::Process) fn Fn() -> MutexGuard<
	'static,
	BBTreeMap<String, super::super::Lease::Struct>,
> {
	match super::Held::Const.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	}
}

use std::sync::MutexGuard;

use bbtree::unsync::BBTreeMap;
