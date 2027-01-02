//! # Hosted::Platform::Process::Supervisor::Runtime::Control::Stop_All: stop every named supervisor in declared shutdown order

/// Stops every named supervisor in ascending `(Shutdown_Order, Name)` order.
pub async fn Fn() -> usize {
	let Entries = Lookup_All();

	let mut Ordered: Vec<(u32, String, Arc<Supervisor_Inner>)> = Entries
		.into_iter()
		.map(|Inner| {
			let Order = Lock(&Inner.State).Shutdown_Order;

			(Order, Inner.Name.clone(), Inner)
		})
		.collect();

	Ordered.sort_by(|Left, Right| {
		Left.0.cmp(&Right.0).then_with(|| Left.1.cmp(&Right.1))
	});

	let mut Stopped = 0usize;

	for (_, _, Inner) in Ordered {
		let Active = {
			let State = Lock(&Inner.State);

			matches!(
				State.Phase,
				Phase::Starting
					| Phase::Ready
					| Phase::Stopping
					| Phase::Backing_Off
			)
		};

		Request_Stop_Inner(&Inner);

		let _ = tokio::time::timeout(
			Limit::Stop_Settle::Const,
			Wait_Stopped_Inner(&Inner),
		)
		.await;

		if Active {
			Stopped += 1;
		}
	}

	Stopped
}

use std::sync::Arc;

use crate::Platform::Process::Supervisor::{
	Supervisor_State::Phase,
	Runtime::{
		Attempt::{
			Request_Stop_Inner::Fn as Request_Stop_Inner,
			Wait_Stopped_Inner::Fn as Wait_Stopped_Inner,
		},
		Limit,
		State::{
			Lock::Fn as Lock,
			Lookup_All::Fn as Lookup_All,
			Supervisor_Inner::Struct as Supervisor_Inner,
		},
	},
};
