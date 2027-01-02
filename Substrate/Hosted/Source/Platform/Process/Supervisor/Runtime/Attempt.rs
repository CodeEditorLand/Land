//! # Hosted::Platform::Process::Supervisor::Runtime::Attempt: one supervisor generation actor and its helpers
//!
//! Router for the actor generation leaves; each child owns its contract.

pub(super) mod Emit_Log;

pub(super) mod Probe_Readiness;

pub(super) mod Pump_Logs;

pub(super) mod Request_Stop_Inner;

pub(super) mod Run_Attempt;

pub(super) mod Wait_Ready_Inner;

pub(super) mod Wait_Stopped_Inner;
