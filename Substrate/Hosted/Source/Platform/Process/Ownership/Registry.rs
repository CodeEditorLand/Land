//! # Hosted::Platform::Process::Ownership::Registry: process-wide named lease table
//!
//! ## Contract
//!
//! - `Hold::Fn(Name, Lease) -> Option<Lease>`: stores `Lease` under `Name`,
//!   returning the previous lease (dropping it terminates the previous owned
//!   process).
//! - `Release::Fn(Name) -> bool`: removes and drops the named lease; returns
//!   whether one existed.
//! - `Release_PID::Fn(Name, PID) -> bool`: removes and drops the named lease
//!   only when it still names `PID`; returns whether a matching lease existed.
//! - `Release_All::Fn() -> usize`: drains every lease and drops it outside the
//!   lock, terminating owned children and leaving detached ones running;
//!   returns the number of leases released.
//! - `Has::Fn(Name) -> bool` and `PID::Fn(Name) -> Option<u32>`: read the
//!   table.
//! - `Held` is the one process-wide table; `Lock` recovers a poisoned guard.
//!
//! ## Limits
//!
//! - In-process only: the table does not coordinate across Mountain instances.
//!
//! Schema index: this file declares its children; `Hold`, `Release`,
//! `Release_PID`, `Release_All`, `Has` and `PID` are the named table
//! operations, `Held` is the table and `Lock` guards it.

pub mod Has;

pub mod Held;

pub mod Hold;

pub mod Lock;

pub mod PID;

pub mod Release;

pub mod Release_All;

pub mod Release_PID;
