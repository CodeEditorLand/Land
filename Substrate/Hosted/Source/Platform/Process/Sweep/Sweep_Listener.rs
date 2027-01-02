//! # Hosted::Platform::Process::Sweep::Sweep_Listener: discover listeners on a port, verify each against Expected and terminate only verified stale owners

/// Discovers listeners on `Port`, verifies each against `Expected`, and
/// terminates only verified `Stale` owners.
pub fn Fn(
	Port: u16,

	Expected: &Expected,

	Grace: Duration,
) -> Sweep_Report {
	let Self_PID = std::process::id();

	let Ignore_Case = cfg!(windows);

	let mut Candidates = Vec::new();

	for PID in Listener_PIDs(Port) {
		let Observed = Observe(PID);

		let Verdict = Classify(&Observed, Expected, Self_PID, Ignore_Case);

		let mut Terminated = false;

		if Verdict.Is_Stale() {
			Terminate_Tree(PID, Grace);

			Terminated = !Is_Alive(PID);
		}

		Candidates.push(Sweep_Candidate {
			PID,

			Image: Observed.Image,

			Verdict,

			Terminated,
		});
	}

	Sweep_Report { Port, Candidates }
}

use std::time::Duration;

use crate::Platform::Process::Native::Is_Alive::Fn as Is_Alive;
use crate::Platform::Process::Native::Observe::Fn as Observe;
use crate::Platform::Process::Native::Terminate_Tree::Fn as Terminate_Tree;
use crate::Platform::Process::Verify::Classify::Fn as Classify;
use crate::Platform::Process::Verify::Expected::Struct as Expected;

use super::Listener_PIDs::Fn as Listener_PIDs;
use super::Sweep_Candidate::Struct as Sweep_Candidate;
use super::Sweep_Report::Struct as Sweep_Report;
