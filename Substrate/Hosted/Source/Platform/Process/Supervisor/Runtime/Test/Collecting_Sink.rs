//! # Hosted::Platform::Process::Supervisor::Runtime::Test::Collecting_Sink: event sink collecting emitted supervisor events

pub(super) fn Fn(
	Events: &Arc<Standard_Mutex<Vec<Supervisor_Event>>>,
) -> Event_Sink {
	let Events = Arc::clone(Events);

	Arc::new(move |Event| {
		Events
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner())
			.push(Event);
	})
}

use std::sync::{Arc, Mutex as Standard_Mutex};

use crate::Platform::Process::Supervisor::{Supervisor_Event::Event_Sink, Supervisor_Event::Supervisor_Event};
