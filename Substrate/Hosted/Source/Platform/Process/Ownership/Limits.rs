//! # Hosted::Platform::Process::Ownership::Limits: optional Windows job restrictions carried by an owned lease
//!
//! ## Contract
//!
//! - `Struct`: optional restrictions applied when an `Owned` lease creates its
//!   Windows Job Object: `Memory_Bytes` caps committed memory per process and
//!   job-wide (`JOB_OBJECT_LIMIT_PROCESS_MEMORY` +
//!   `JOB_OBJECT_LIMIT_JOB_MEMORY`), `CPU_Rate` is a hard CPU rate cap
//!   (`JobObjectCpuRateControlInformation`, hundredths of a percent of total
//!   processor capacity) and `Die_On_Unhandled_Exception` sets
//!   `JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION`.
//!   `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` is always set and neither breakaway
//!   flag is ever set.
//! - `Default::default()`: no restrictions (`Memory_Bytes: None`,
//!   `CPU_Rate: None`, `Die_On_Unhandled_Exception: false`); an owned lease
//!   keeps its plain kill-on-close job and Unix owned leases keep the
//!   spawn-time `Specification` policy.
//! - `Is_Empty(&self) -> bool`: whether no Windows job restriction is requested;
//!   `Hosted::Process::Child::Child::Adopt` treats a non-empty value as a required
//!   lease, so failing to attach kills and reaps the child and `Spawn::Live`
//!   returns `Error::Spawn` instead of leaving an unconfined child.
//!
//! ## Limits
//!
//! - Windows job limits only: the Unix/macOS pre-exec policy (`Process_Group`
//!   `process_group(0)`, `RLIMIT_AS` `Memory_Limit_Bytes`, `PR_SET_PDEATHSIG`
//!   `Parent_Death_Signal`, `Sandbox_Profile` `/usr/bin/sandbox-exec`) stays on
//!   `Hosted::Process::Specification::Specification` and is applied by `Spawn::Build_Command`
//!   before `exec`; the `Detached` ownership policy ignores limits.
//! - `Memory_Bytes` counts committed memory on Windows (`RLIMIT_AS` on Unix is
//!   virtual address space, set through `Specification::Memory_Limit_Bytes`),
//!   not resident set size.
//! - `CPU_Rate` accepts `1..=10000` hundredths of a percent; the OS may refuse
//!   rate control on unsupported configurations, in which case lease attachment
//!   fails closed.

/// Optional restrictions applied to an owned lease's Windows job object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Struct {
	/// Cap committed memory per process and job-wide, in bytes; `None` leaves
	/// both uncapped.
	pub Memory_Bytes: Option<usize>,

	/// Hard CPU rate cap in hundredths of a percent of total processor
	/// capacity; `None` leaves the CPU rate uncapped.
	pub CPU_Rate: Option<u32>,

	/// Set `JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION` on the job.
	pub Die_On_Unhandled_Exception: bool,
}

impl Struct {
	/// Whether no Windows job restriction is requested.
	pub fn Is_Empty(&self) -> bool {
		self.Memory_Bytes.is_none()
			&& self.CPU_Rate.is_none()
			&& !self.Die_On_Unhandled_Exception
	}
}
