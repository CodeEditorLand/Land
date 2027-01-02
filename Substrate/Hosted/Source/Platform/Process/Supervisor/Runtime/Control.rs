//! # Hosted::Platform::Process::Supervisor::Runtime::Control: stop, wait and named restart controls
//!
//! Router for the stop, wait and named restart control leaves; each child owns
//! its contract.

pub mod Restart;

pub mod Stop;

pub mod Stop_All;

pub mod Stop_And_Wait;

pub mod Wait_Stopped;
