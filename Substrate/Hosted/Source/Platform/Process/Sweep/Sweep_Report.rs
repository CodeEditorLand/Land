//! # Hosted::Platform::Process::Sweep::Sweep_Report: the result of one verified stale-owner sweep

/// The result of one verified stale-owner sweep.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Port that was inspected.
	pub Port: u16,

	/// Every listener found on the port, in ascending PID order.
	pub Candidates: Vec<Sweep_Candidate>,
}

use super::Sweep_Candidate::Struct as Sweep_Candidate;
