//! # LibraryStore::Build::Check::Run::Procedure: procedure, port and stub-route checks
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.

pub mod Every_Port_Has_A_Lifecycle;

pub mod Every_Settled_Step_Has_A_Receipt;

pub mod Every_Stub_Route_Has_A_Decision;

pub mod Procedure_Hooks;
