//! # Hosted::Platform::Process::Supervisor::Runtime::State::Spawn_Slot: one-shot sender reporting the spawn outcome

/// One-shot sender used to report the spawn outcome to `Start`.
pub(in crate::Platform::Process::Supervisor::Runtime) type Type =
	Arc<Mutex<Option<oneshot::Sender<Result<u32, Start_Error>>>>>;

use std::sync::{Arc, Mutex};

use tokio::sync::oneshot;

use super::super::Start_Error::Enum as Start_Error;
