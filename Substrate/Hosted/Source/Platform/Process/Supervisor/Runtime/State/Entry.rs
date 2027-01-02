//! # Hosted::Platform::Process::Supervisor::Runtime::State::Entry: return the named supervisor, creating an idle entry when absent

/// Returns the named supervisor, creating an idle entry when absent.
pub(in crate::Platform::Process::Supervisor::Runtime) fn Fn(Name: &str) -> Arc<Supervisor_Inner> {
	let mut Table = Lock(&super::Table::Const);

	let Inner: &Arc<Supervisor_Inner> = Table
		.entry(Name.to_string())
		.or_insert_with(|| Arc::new(Supervisor_Inner::New(Name)));

	Arc::clone(Inner)
}

use std::sync::Arc;

use super::Lock::Fn as Lock;
use super::Supervisor_Inner::Struct as Supervisor_Inner;
