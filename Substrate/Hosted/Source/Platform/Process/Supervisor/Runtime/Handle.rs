//! # Hosted::Platform::Process::Supervisor::Runtime::Handle: cloneable handle to one named supervisor

/// Cloneable handle to one named supervisor.
#[derive(Clone)]
pub struct Struct {
	pub(in crate::Platform::Process::Supervisor::Runtime) Inner:
		Arc<Supervisor_Inner>,
}

pub mod Name;

pub mod PID;

pub mod Request_Stop;

pub mod Snapshot;

pub mod Stop;

pub mod Wait_Ready;

pub mod Wait_Stopped;

use std::sync::Arc;

use super::State::Supervisor_Inner::Struct as Supervisor_Inner;
