//! # Hosted::Platform::Process: one owner for child process leases, tree termination, verified stale-owner sweep and exit release
//!
//! ## Contract
//!
//! - `Policy::Enum`: `Owned` children are killed with their whole tree when the
//!   lease is dropped or the host exits; `Detached` children are explicitly
//!   allowed to outlive the host and are never signalled by this module.
//! - `Lease::Attach(PID, Policy, Grace) -> Result<Lease, String>`: on Windows
//!   an `Owned` lease creates a Job Object, sets
//!   `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, assigns `PID` to it and retains the
//!   job handle for the lifetime of the lease, so closing the handle (drop,
//!   release, process exit, crash or `TerminateProcess`) kills every process
//!   still in the job. On Unix an `Owned` lease terminates the process group
//!   (or the direct PID when no group with that id exists) with `SIGTERM`,
//!   `Grace`, then `SIGKILL`. `Detached` records only the PID.
//! - `Lease::Terminate(&self)`: immediate whole-tree termination for an owned
//!   lease (`TerminateJobObject` on Windows; group/PID `SIGKILL` after grace on
//!   Unix). Dropping an owned lease releases it: on Windows closing the job
//!   handle is the kill-on-close signal; on Unix it runs the same termination.
//! - `Lease::Usage(&self) -> Usage`: aggregate CPU time and peak working set
//!   accounted to the lease's Windows job object (including terminated
//!   descendants) when the platform exposes job accounting; `None` fields
//!   elsewhere.
//! - `Registry::{Hold, Release, Release_PID, Release_All, Has, PID}`: the
//!   process-wide named lease table. `Hold` replaces a same-named lease
//!   (returning the previous one so dropping it terminates the old owned
//!   process); `Release` removes and drops one lease; `Release_PID` removes and
//!   drops it only when the stored lease still names that PID, so a late reaper
//!   or hard kill cannot drop a newer lease for the same name; `Release_All`
//!   drains and drops every lease, which terminates all owned children and
//!   leaves detached ones running.
//! - `Terminate_Tree(PID, Grace) -> usize`: cross-platform tree termination for
//!   a process this module does not hold a lease for. Windows snapshots the
//!   process tree with `CreateToolhelp32Snapshot`, then calls
//!   `TerminateProcess` on every descendant and finally the root; it never
//!   shells out to `taskkill`. Unix signals the descendants/group with
//!   `SIGTERM`, waits `Grace`, then `SIGKILL`s. PID `0` and the current process
//!   are refused.
//! - `Observe(PID) -> Observed`: one process identity snapshot (`Image`,
//!   `Command_Line`, `Created_At` epoch milliseconds, any of which may be
//!   missing when the process cannot be queried). Windows uses
//!   `QueryFullProcessImageNameW`, `NtQueryInformationProcess` command-line
//!   information and `GetProcessTimes`; Linux reads `/proc/<pid>`.
//! - `Expected`: the verified-owner description: required `Image` basename,
//!   required `Command_Line_Fragments` (all must occur), and required
//!   `Created_Before` epoch-millisecond upper bound (the candidate must have
//!   been created strictly before it; callers pass `Current_Created_At()` of
//!   the host so a concurrent or newer instance is never stale).
//! - `Classify(&Observed, &Expected, Self_PID, Ignore_Case) -> Verdict`: pure
//!   ownership decision. `Self_Process` for the host PID; `Unverified` for a
//!   missing image, missing command line when fragments are required, missing
//!   creation time or empty expected image; `Foreign_Image` for another image
//!   basename; `Foreign_Command_Line` when a required fragment is absent;
//!   `Newer_Than_Bound` when the process was created at or after
//!   `Created_Before`; only a process passing every check is `Stale`.
//! - `Listener_PIDs(Port) -> Vec<u32>`: listening TCP sockets on `Port` and
//!   their owning PIDs (Windows `GetExtendedTcpTable` IPv4 and IPv6; Linux
//!   `/proc/net/tcp{,6}` + `/proc/<pid>/fd` socket inodes; other Unix platforms
//!   return empty).
//! - `Sweep_Listener(Port, &Expected, Grace) -> Sweep_Report`: discovers
//!   listeners, observes each, classifies, terminates only `Stale` owners via
//!   `Terminate_Tree`, and reports every candidate with its verdict and whether
//!   termination left it dead. A listener that fails any verification check is
//!   reported and left running: there is no blind port kill.
//! - `Current_Created_At() -> Option<u64>`: this process's creation time in
//!   epoch milliseconds (Windows `GetProcessTimes`; Linux `/proc/self/stat`
//!   with `/proc/stat` `btime`; other platforms `None`, which makes callers
//!   refuse an unverified sweep).
//! - `Is_Alive(PID) -> bool`: best-effort liveness probe. Windows uses
//!   `OpenProcess` plus a zero-timeout wait and treats `ERROR_ACCESS_DENIED` as
//!   alive. Unix uses `kill(PID, 0)`: success and `EPERM` (the process exists
//!   but belongs to another user) are alive, `ESRCH` is dead, and any other
//!   probe error is conservatively alive/unknown. PID `0` is never alive.
//! - `Install_Exit_Hook()`: idempotently chains the process panic hook so a
//!   panic calls `Registry::Release_All()` before the previous hook runs, and
//!   on Unix registers an `atexit` handler for `std::process::exit`; Windows
//!   normal and forced exits are covered by the job handles themselves.
//! - Pure helpers `Image_Matches`, `Command_Line_Matches`,
//!   `Port_From_Network_Order`, `Select_Listener_PIDs`, `Collect_Descendants`,
//!   `File_Time_To_Unix_Millis` and Unix-only `Unix_Is_Alive_From_Error` carry
//!   the classification/ownership logic with no OS calls so they can be
//!   compiled and tested in isolation.
//! - `Supervisor` is the one typed supervisor/state machine for named
//!   long-lived children (Cocoon, Air, the vanilla server, sidecars):
//!   `ChildSpecification` (shared `Hosted::Process::Specification` command,
//!   readiness probe, restart/backoff policy, shutdown order, ownership, lease
//!   grace, bounded log channel and correlated `Event_Sink`),
//!   `Start`/`Handle`/`Stop`/`Stop_All`, named restart controls, ordered
//!   shutdown, correlated `Log_Record`/`Supervisor_Event` streams and the pure
//!   `Supervisor_State` machine. It reuses this module's `Lease`, `Registry`,
//!   `Terminate_Tree` and `Is_Alive` for orphan prevention and settlement.
//!
//! ## Limits
//!
//! - Windows job assignment happens immediately after spawn; a descendant
//!   created in the narrow interval before `AssignProcessToJobObject` could
//!   escape the job (owned callers assign before forwarding IO or awaiting
//!   work). `Terminate_Tree` covers existing descendants through the parent
//!   snapshot even when the job assignment failed.
//! - Windows `Terminate_Tree` cannot enumerate a process tree that no longer
//!   has a live parent link, and `CreateToolhelp32Snapshot` is a snapshot:
//!   processes spawned after it are not included. Owned children do not rely on
//!   the snapshot because the job object owns the whole tree.
//! - `Observe` and `Sweep_Listener` cannot verify protected processes or
//!   processes whose command line/creation time is unreadable; those are
//!   `Unverified` and never terminated. IPv6 listeners are discovered on
//!   Windows only; Linux `/proc` parsing is Linux-only and other Unix platforms
//!   report no listeners and no creation time (safe no-op sweep).
//! - `Is_Alive` can report an unreaped zombie as alive on Unix, and any Unix
//!   probe failure other than `ESRCH` (including `EPERM`) is conservatively
//!   alive/unknown; `Terminate_Tree` is bounded by `Grace` regardless.
//! - `Registry` is in-process only; it does not coordinate across Mountain
//!   instances. Cross-instance safety comes from `Sweep_Listener` requiring the
//!   image, command line and creation-time bound to match a pre-existing stale
//!   owner.
//! - No Element, product or author names live here; callers pass their own
//!   registry names, image names and command-line fragments.
//!
//! Schema index: this file declares its child `Supervisor` and holds the
//! lease, sweep, observation and termination items directly.

pub mod Supervisor;

pub mod Usage;

/// How an owned process relates to its host lifetime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
	/// Killed with its whole tree when the lease is dropped or the host exits.
	Owned,

	/// Explicitly allowed to outlive the host; never signalled by this module.
	Detached,
}

/// The verified-owner description used to classify a listener candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expected {
	/// Required executable basename (for example `node.exe`).
	pub Image: String,

	/// Command-line fragments that must all occur in the observed command
	/// line.
	pub Command_Line_Fragments: Vec<String>,

	/// Candidate creation time (epoch milliseconds) must be strictly below
	/// this bound. Callers pass `Current_Created_At()` of the host process.
	pub Created_Before: u64,
}

/// One observed process identity; `None` fields could not be queried.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observed {
	/// Process ID the identity was read for.
	pub PID: u32,

	/// Executable path or basename reported by the OS.
	pub Image: Option<String>,

	/// Full command line reported by the OS.
	pub Command_Line: Option<String>,

	/// Creation time in epoch milliseconds.
	pub Created_At: Option<u64>,
}

impl Observed {
	/// An identity snapshot whose fields could not be read.
	pub fn Missing(PID: u32) -> Self {
		Self { PID, Image: None, Command_Line: None, Created_At: None }
	}
}

/// The ownership decision for one observed process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
	/// Matches every verified-owner check and may be terminated.
	Stale,

	/// The observed PID is the host process itself.
	Self_Process,

	/// A required identity field is missing or the expected description is
	/// empty; the process must be left running.
	Unverified,

	/// The executable basename does not match the expected image.
	Foreign_Image,

	/// The command line does not contain every required fragment.
	Foreign_Command_Line,

	/// The process was created at or after the creation-time bound, so it is
	/// not older than the host that wants to sweep it.
	Newer_Than_Bound,
}

impl Verdict {
	/// Stable lowercase-free label for logs and reports.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::Stale => "Stale",

			Self::Self_Process => "SelfProcess",

			Self::Unverified => "Unverified",

			Self::Foreign_Image => "ForeignImage",

			Self::Foreign_Command_Line => "ForeignCommandLine",

			Self::Newer_Than_Bound => "NewerThanBound",
		}
	}

	/// Whether this verdict authorizes termination.
	pub fn Is_Stale(&self) -> bool { matches!(self, Self::Stale) }
}

/// One listener candidate examined by `Sweep_Listener`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sweep_Candidate {
	/// Listening process ID.
	pub PID: u32,

	/// Observed executable path or basename, when readable.
	pub Image: Option<String>,

	/// Ownership decision.
	pub Verdict: Verdict,

	/// Whether termination was issued and the process was no longer alive.
	pub Terminated: bool,
}

/// The result of one verified stale-owner sweep.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sweep_Report {
	/// Port that was inspected.
	pub Port: u16,

	/// Every listener found on the port, in ascending PID order.
	pub Candidates: Vec<Sweep_Candidate>,
}

/// Returns the basename of an image path or bare image name.
pub fn File_Name(Value: &str) -> String {
	let Trimmed = Value.trim().trim_matches('"');

	Trimmed.rsplit(['\\', '/']).next().unwrap_or("").to_string()
}

/// Compares expected and observed image basenames.
pub fn Image_Matches(
	Expected: &str,

	Observed: &str,

	Ignore_Case: bool,
) -> bool {
	let Left = File_Name(Expected);

	let Right = File_Name(Observed);

	if Left.is_empty() || Right.is_empty() {
		return false;
	}

	if Ignore_Case { Left.eq_ignore_ascii_case(&Right) } else { Left == Right }
}

/// Whether `Haystack` contains `Needle`, optionally folding ASCII case.
pub fn Contains_Fragment(
	Haystack: &str,

	Needle: &str,

	Ignore_Case: bool,
) -> bool {
	if Needle.is_empty() {
		return true;
	}

	if Ignore_Case {
		Haystack.to_ascii_lowercase().contains(&Needle.to_ascii_lowercase())
	} else {
		Haystack.contains(Needle)
	}
}

/// Whether the observed command line contains every non-empty fragment.
pub fn Command_Line_Matches(
	Command_Line: &str,

	Fragments: &[String],

	Ignore_Case: bool,
) -> bool {
	Fragments
		.iter()
		.filter(|Fragment| !Fragment.is_empty())
		.all(|Fragment| Contains_Fragment(Command_Line, Fragment, Ignore_Case))
}

/// Decodes a Windows `MIB_TCPROW_OWNER_PID.dwLocalPort` network-order value.
pub fn Port_From_Network_Order(Value: u32) -> u16 { u16::from_be(Value as u16) }

/// Selects the owning PIDs of LISTEN rows on `Port`.
pub fn Select_Listener_PIDs(
	Entries: &[(u16, u32, u32)],

	Port: u16,
) -> Vec<u32> {
	let mut PIDs = BBTreeSet::new();

	for &(Local_Port, State, PID) in Entries {
		if Local_Port == Port && State == TCP_STATE_LISTEN && PID != 0 {
			PIDs.insert(PID);
		}
	}

	PIDs.into_iter().collect()
}

/// Collects every descendant of `Root` from `(PID, Parent_PID)` rows.
pub fn Collect_Descendants(Rows: &[(u32, u32)], Root: u32) -> Vec<u32> {
	let mut Children: BBTreeMap<u32, Vec<u32>> = BBTreeMap::new();

	for &(PID, Parent) in Rows {
		if PID != 0 && PID != Parent {
			Children.entry(Parent).or_default().push(PID);
		}
	}

	let mut Seen = BBTreeSet::new();

	let mut Pending = vec![Root];

	let mut Out = Vec::new();

	while let Some(Current) = Pending.pop() {
		if let Some(List) = Children.get(&Current) {
			for &Child in List {
				if Child != Root && Seen.insert(Child) {
					Out.push(Child);

					Pending.push(Child);
				}
			}
		}
	}

	Out
}

/// Converts a Windows `FILETIME` 100-nanosecond count to epoch milliseconds.
pub fn File_Time_To_Unix_Millis(Raw: u64) -> Option<u64> {
	if Raw == 0 {
		return None;
	}

	Some(Raw.saturating_sub(WINDOWS_EPOCH_DIFFERENCE) / 10_000)
}

/// Pure ownership decision for one observed process.
pub fn Classify(
	Observed: &Observed,

	Expected: &Expected,

	Self_PID: u32,

	Ignore_Case: bool,
) -> Verdict {
	if Observed.PID == Self_PID {
		return Verdict::Self_Process;
	}

	if Observed.PID == 0 || File_Name(&Expected.Image).is_empty() {
		return Verdict::Unverified;
	}

	let Some(Image) = Observed.Image.as_deref() else {
		return Verdict::Unverified;
	};

	if !Image_Matches(&Expected.Image, Image, Ignore_Case) {
		return Verdict::Foreign_Image;
	}

	let Requires_Command_Line = Expected
		.Command_Line_Fragments
		.iter()
		.any(|Fragment| !Fragment.is_empty());

	if Requires_Command_Line {
		let Some(Command_Line) = Observed.Command_Line.as_deref() else {
			return Verdict::Unverified;
		};

		if !Command_Line_Matches(
			Command_Line,
			&Expected.Command_Line_Fragments,
			Ignore_Case,
		) {
			return Verdict::Foreign_Command_Line;
		}
	}

	let Some(Created_At) = Observed.Created_At else {
		return Verdict::Unverified;
	};

	if Created_At >= Expected.Created_Before {
		return Verdict::Newer_Than_Bound;
	}

	Verdict::Stale
}

/// One owned or detached process lease.
///
/// Dropping an owned lease releases it: on Windows the retained job handle is
/// closed, which triggers `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`; on Unix the
/// process group is terminated. A detached lease is only a PID record.
pub struct Lease {
	PID: u32,

	Policy: Policy,

	Grace: Duration,

	#[cfg(windows)]
	Job: usize,
}

impl Lease {
	/// Attaches `PID` under `Policy`.
	///
	/// # Errors
	///
	/// Returns a message naming the failed Windows call when an `Owned` job
	/// object cannot be created, configured or assigned to `PID`; `PID` zero is
	/// always refused. Unix attachment cannot fail for a non-zero PID.
	pub fn Attach(
		PID: u32,

		Policy: Policy,

		Grace: Duration,
	) -> Result<Self, String> {
		if PID == 0 {
			return Err(String::from("cannot attach a process lease to PID 0"));
		}

		match Policy {
			Policy::Detached => {
				Ok(Self {
					PID,

					Policy,

					Grace,

					#[cfg(windows)]
					Job: 0,
				})
			},

			Policy::Owned => {
				#[cfg(windows)]
				{
					let Job = Windows_Attach(PID)?;

					Ok(Self { PID, Policy, Grace, Job })
				}

				#[cfg(not(windows))]
				{
					Ok(Self { PID, Policy, Grace })
				}
			},
		}
	}

	/// The leased process ID.
	pub fn PID(&self) -> u32 { self.PID }

	/// The lease policy.
	pub fn Policy(&self) -> Policy { self.Policy }

	/// Grace used by Unix termination.
	pub fn Grace(&self) -> Duration { self.Grace }

	/// Aggregate child usage accounted to this lease's job, when the platform
	/// exposes job accounting.
	pub fn Usage(&self) -> crate::Platform::Process::Usage::Usage {
		#[cfg(windows)]
		{
			if self.Job != 0 {
				return crate::Platform::Process::Usage::Read_Job(self.Job);
			}
		}

		crate::Platform::Process::Usage::Usage::default()
	}

	/// Whether this lease explicitly allows the process to outlive the host.
	pub fn Is_Detached(&self) -> bool {
		matches!(self.Policy, Policy::Detached)
	}

	/// Whether the lease currently holds a Windows kill-on-close job handle or
	/// an owned Unix process.
	pub fn Is_Enforced(&self) -> bool {
		#[cfg(windows)]
		{
			self.Job != 0
		}

		#[cfg(not(windows))]
		{
			!self.Is_Detached()
		}
	}

	/// Immediately terminates the whole tree owned by this lease. Detached
	/// leases are left running.
	pub fn Terminate(&self) {
		if self.Is_Detached() {
			return;
		}

		#[cfg(windows)]
		{
			if self.Job != 0 {
				Windows_Terminate_Job(self.Job);
			} else {
				let _ = Windows_Terminate_Tree(self.PID);
			}
		}

		#[cfg(unix)]
		{
			let _ = Unix_Terminate_Tree(self.PID, self.Grace);
		}

		#[cfg(not(any(windows, unix)))]
		{
			let _ = (self.PID, self.Grace);
		}
	}
}

impl Drop for Lease {
	fn drop(&mut self) {
		if self.Is_Detached() {
			return;
		}

		#[cfg(windows)]
		{
			if self.Job != 0 {
				let Job = std::mem::replace(&mut self.Job, 0);

				Windows_Close_Handle(Job);
			} else {
				let _ = Windows_Terminate_Tree(self.PID);
			}
		}

		#[cfg(unix)]
		{
			let _ = Unix_Terminate_Tree(self.PID, self.Grace);
		}

		#[cfg(not(any(windows, unix)))]
		{
			let _ = (self.PID, self.Grace);
		}
	}
}

/// Process-wide named lease table.
pub mod Registry {
	static Held: Mutex<BBTreeMap<String, super::Lease>> =
		Mutex::new(BBTreeMap::new());

	/// Stores `Lease` under `Name`, returning the previous lease (dropping it
	/// terminates the previous owned process).
	pub fn Hold(Name: &str, Lease: super::Lease) -> Option<super::Lease> {
		Lock().insert(Name.to_string(), Lease)
	}

	/// Removes and drops the named lease; returns whether one existed.
	pub fn Release(Name: &str) -> bool {
		let Taken = { Lock().remove(Name) };

		match Taken {
			Some(Lease) => {
				drop(Lease);

				true
			},

			None => false,
		}
	}

	/// Removes and drops the named lease only when it still names `PID`;
	/// returns whether a matching lease existed.
	pub fn Release_PID(Name: &str, PID: u32) -> bool {
		let Taken = {
			let mut Guard = Lock();

			if Guard.get(Name).map(super::Lease::PID) == Some(PID) {
				Guard.remove(Name)
			} else {
				None
			}
		};

		match Taken {
			Some(Lease) => {
				drop(Lease);

				true
			},

			None => false,
		}
	}

	/// Drains every lease and drops it outside the lock, terminating owned
	/// children and leaving detached ones running. Returns the number of
	/// leases released.
	pub fn Release_All() -> usize {
		let Taken = {
			let mut Guard = Lock();

			std::mem::take(&mut *Guard)
		};

		let Count = Taken.len();

		drop(Taken);

		Count
	}

	/// Whether a lease is currently held under `Name`.
	pub fn Has(Name: &str) -> bool { Lock().contains_key(Name) }

	/// The PID of the lease held under `Name`.
	pub fn PID(Name: &str) -> Option<u32> {
		Lock().get(Name).map(super::Lease::PID)
	}

	/// Locks the table, recovering a poisoned guard.
	fn Lock() -> MutexGuard<'static, BBTreeMap<String, super::Lease>> {
		match Held.lock() {
			Ok(Guard) => Guard,

			Err(Poisoned) => Poisoned.into_inner(),
		}
	}

	use std::sync::{Mutex, MutexGuard};

	use bbtree::unsync::BBTreeMap;
}

/// Chains the process panic hook and, on Unix, an `atexit` handler so owned
/// leases are released before the previous hook runs or the process exits.
/// Safe to call more than once; only the first call installs the hooks.
pub fn Install_Exit_Hook() {
	static INSTALLED: Once = Once::new();

	INSTALLED.call_once(|| {
		let Previous = std::panic::take_hook();

		std::panic::set_hook(Box::new(move |Information| {
			let _ = Registry::Release_All();

			Previous(Information);
		}));

		#[cfg(unix)]
		{
			// SAFETY: the callback only drains a process-wide mutex and drops
			// owned leases; it is registered once and never unregistered.
			unsafe {
				libc::atexit(Unix_At_Exit);
			}
		}
	});
}

/// `atexit` callback registered by `Install_Exit_Hook` on Unix.
#[cfg(unix)]
extern "C" fn Unix_At_Exit() { let _ = Registry::Release_All(); }

/// Reads one process identity snapshot.
pub fn Observe(PID: u32) -> Observed {
	#[cfg(windows)]
	{
		Windows_Observe(PID)
	}

	#[cfg(target_os = "linux")]
	{
		Unix_Observe(PID)
	}

	#[cfg(not(any(windows, target_os = "linux")))]
	{
		Observed::Missing(PID)
	}
}

/// Whether `PID` still names a live process.
///
/// PID `0` is never alive. On Unix `kill(PID, 0)` success and `EPERM` mean
/// alive (the process exists, possibly owned by another user), `ESRCH` means
/// dead, and any other probe error is conservatively alive/unknown. Windows
/// treats `OpenProcess` `ERROR_ACCESS_DENIED` as alive and an exited handle as
/// dead.
pub fn Is_Alive(PID: u32) -> bool {
	if PID == 0 {
		return false;
	}

	#[cfg(windows)]
	{
		Windows_Is_Alive(PID)
	}

	#[cfg(unix)]
	{
		Unix_Is_Alive(PID)
	}

	#[cfg(not(any(windows, unix)))]
	{
		false
	}
}

/// This process's creation time in epoch milliseconds.
pub fn Current_Created_At() -> Option<u64> {
	#[cfg(windows)]
	{
		Windows_Current_Created_At()
	}

	#[cfg(target_os = "linux")]
	{
		Linux_Process_Created_At(std::process::id())
	}

	#[cfg(not(any(windows, target_os = "linux")))]
	{
		None
	}
}

/// Terminates the process tree rooted at `PID`, returning how many processes
/// were signalled. PID `0` and the current process are refused.
pub fn Terminate_Tree(PID: u32, Grace: Duration) -> usize {
	if PID == 0 || PID == std::process::id() {
		return 0;
	}

	#[cfg(windows)]
	{
		let _ = Grace;

		Windows_Terminate_Tree(PID)
	}

	#[cfg(unix)]
	{
		Unix_Terminate_Tree(PID, Grace)
	}

	#[cfg(not(any(windows, unix)))]
	{
		let _ = (PID, Grace);

		0
	}
}

/// The PIDs listening on TCP `Port`.
pub fn Listener_PIDs(Port: u16) -> Vec<u32> {
	#[cfg(windows)]
	{
		Windows_Listener_PIDs(Port)
	}

	#[cfg(target_os = "linux")]
	{
		Linux_Listener_PIDs(Port)
	}

	#[cfg(not(any(windows, target_os = "linux")))]
	{
		let _ = Port;

		Vec::new()
	}
}

/// Discovers listeners on `Port`, verifies each against `Expected`, and
/// terminates only verified `Stale` owners.
pub fn Sweep_Listener(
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

/// State value used by Windows `MIB_TCPROW_OWNER_PID.dwState` for LISTEN.
const TCP_STATE_LISTEN: u32 = 2;

/// Seconds between the Windows `FILETIME` epoch (1601-01-01) and the Unix
/// epoch (1970-01-01), in 100-nanosecond ticks.
const WINDOWS_EPOCH_DIFFERENCE: u64 = 116_444_736_000_000_000;

/// Creates, configures and assigns a kill-on-close job object to `PID`.
#[cfg(windows)]
fn Windows_Attach(PID: u32) -> Result<usize, String> {
	// SAFETY: null attributes and a null name request an unnamed job with
	// default security; the returned handle is owned by the caller.
	let Raw =
		unsafe { CreateJobObjectW(std::ptr::null_mut(), std::ptr::null()) };

	if Raw.is_null() {
		return Err(format!(
			"CreateJobObjectW failed with Windows error {}",
			Windows_Last_Error()
		));
	}

	let Job = Raw as usize;

	let Extended = Job_Extended_Limit_Information {
		BasicLimitInformation: Job_Basic_Limit_Information {
			LimitFlags: JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,

			..Default::default()
		},

		..Default::default()
	};

	// SAFETY: `Extended` is a valid JOBOBJECT_EXTENDED_LIMIT_INFORMATION that
	// outlives the call; class 9 is JobObjectExtendedLimitInformation.
	let Configured = unsafe {
		SetInformationJobObject(
			Raw,
			JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS,
			(&Extended as *const Job_Extended_Limit_Information).cast(),
			std::mem::size_of::<Job_Extended_Limit_Information>() as u32,
		)
	};

	if Configured == 0 {
		let Error = Windows_Last_Error();

		Windows_Close_Handle(Job);

		return Err(format!(
			"SetInformationJobObject failed with Windows error {Error}"
		));
	}

	// PROCESS_SET_QUOTA and PROCESS_TERMINATE are the rights required by
	// AssignProcessToJobObject.
	let Process =
		unsafe { OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, 0, PID) };

	if Process.is_null() {
		let Error = Windows_Last_Error();

		Windows_Close_Handle(Job);

		return Err(format!(
			"OpenProcess({PID}) failed with Windows error {Error}"
		));
	}

	// SAFETY: both handles are valid for the duration of the call.
	let Assigned = unsafe { AssignProcessToJobObject(Raw, Process) };

	let Assign_Error =
		if Assigned == 0 { Some(Windows_Last_Error()) } else { None };

	// SAFETY: the process handle was opened above and is not used again.
	unsafe {
		CloseHandle(Process);
	}

	if let Some(Error) = Assign_Error {
		Windows_Close_Handle(Job);

		return Err(format!(
			"AssignProcessToJobObject({PID}) failed with Windows error {Error}"
		));
	}

	Ok(Job)
}

/// Closes one raw handle when non-zero.
#[cfg(windows)]
fn Windows_Close_Handle(Handle: usize) {
	if Handle != 0 {
		// SAFETY: the handle is an owned job or snapshot handle closed once.
		unsafe {
			CloseHandle(Handle as *mut std::ffi::c_void);
		}
	}
}

/// Terminates every process in the job with exit code 1.
#[cfg(windows)]
fn Windows_Terminate_Job(Handle: usize) {
	if Handle != 0 {
		// SAFETY: the handle is an owned job object.
		unsafe {
			TerminateJobObject(Handle as *mut std::ffi::c_void, 1);
		}
	}
}

/// The calling thread's last Windows error code.
#[cfg(windows)]
fn Windows_Last_Error() -> u32 {
	// SAFETY: GetLastError reads thread-local state and has no preconditions.
	unsafe { GetLastError() }
}

/// Reads image, command line and creation time for `PID`.
#[cfg(windows)]
fn Windows_Observe(PID: u32) -> Observed {
	if PID == 0 {
		return Observed::Missing(PID);
	}

	// SAFETY: OpenProcess returns an owned handle or null.
	let Process =
		unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, PID) };

	if Process.is_null() {
		return Observed::Missing(PID);
	}

	let Image = Windows_Image_Path(Process);

	let Command_Line = Windows_Command_Line(Process);

	let Created_At = Windows_Creation_Time(Process);

	// SAFETY: the process handle is valid and not used again.
	unsafe {
		CloseHandle(Process);
	}

	Observed { PID, Image, Command_Line, Created_At }
}

/// Queries the full executable path of an open process.
#[cfg(windows)]
fn Windows_Image_Path(Process: *mut std::ffi::c_void) -> Option<String> {
	let mut Buffer = vec![0u16; 32_768];

	let mut Size = Buffer.len() as u32;

	// SAFETY: Buffer is writable for Size UTF-16 code units.
	let Succeeded = unsafe {
		QueryFullProcessImageNameW(Process, 0, Buffer.as_mut_ptr(), &mut Size)
	};

	if Succeeded == 0 || Size == 0 {
		return None;
	}

	Some(String::from_utf16_lossy(&Buffer[..Size as usize]))
}

/// Queries the command line of an open process through
/// `ProcessCommandLineInformation` (class 60).
#[cfg(windows)]
fn Windows_Command_Line(Process: *mut std::ffi::c_void) -> Option<String> {
	let mut Buffer = vec![0u8; 4096];

	let mut Returned = 0u32;

	// SAFETY: Buffer is writable for its length; Returned is a valid out slot.
	let mut Status = unsafe {
		NtQueryInformationProcess(
			Process,
			PROCESS_COMMAND_LINE_INFORMATION,
			Buffer.as_mut_ptr().cast(),
			Buffer.len() as u32,
			&mut Returned,
		)
	};

	if Status == STATUS_INFO_LENGTH_MISMATCH
		|| Status == STATUS_BUFFER_TOO_SMALL
	{
		let Needed = Returned as usize;

		if Needed == 0 || Needed > 1_048_576 {
			return None;
		}

		Buffer = vec![0u8; Needed + std::mem::size_of::<Unicode_String>()];

		// SAFETY: the resized buffer is writable for its full length.
		Status = unsafe {
			NtQueryInformationProcess(
				Process,
				PROCESS_COMMAND_LINE_INFORMATION,
				Buffer.as_mut_ptr().cast(),
				Buffer.len() as u32,
				&mut Returned,
			)
		};
	}

	if Status < 0 {
		return None;
	}

	if Buffer.len() < std::mem::size_of::<Unicode_String>() {
		return None;
	}

	// SAFETY: the status is success, so the buffer starts with a valid
	// UNICODE_STRING whose Buffer points inside this same allocation.
	let Header = unsafe {
		std::ptr::read_unaligned(Buffer.as_ptr().cast::<Unicode_String>())
	};

	let Length = Header.Length as usize;

	if Length == 0 {
		return Some(String::new());
	}

	if Header.Buffer.is_null() || Length % 2 != 0 {
		return None;
	}

	let Start = Buffer.as_ptr() as usize;

	let End = Start.checked_add(Buffer.len())?;

	let At = Header.Buffer as usize;

	if At < Start || At.checked_add(Length)? > End {
		return None;
	}

	// SAFETY: the range was checked to lie inside the live buffer and is
	// aligned to u16 because it starts at a UNICODE_STRING buffer.
	let Wide = unsafe { std::slice::from_raw_parts(Header.Buffer, Length / 2) };

	Some(String::from_utf16_lossy(Wide))
}

/// Reads the creation time of an open process as epoch milliseconds.
#[cfg(windows)]
fn Windows_Creation_Time(Process: *mut std::ffi::c_void) -> Option<u64> {
	let mut Creation = File_Time::default();

	let mut Exit = File_Time::default();

	let mut Kernel = File_Time::default();

	let mut User = File_Time::default();

	// SAFETY: all four out pointers reference valid FILETIME values.
	let Succeeded = unsafe {
		GetProcessTimes(
			Process,
			&mut Creation,
			&mut Exit,
			&mut Kernel,
			&mut User,
		)
	};

	if Succeeded == 0 {
		return None;
	}

	let Raw = ((Creation.dwHighDateTime as u64) << 32)
		| Creation.dwLowDateTime as u64;

	File_Time_To_Unix_Millis(Raw)
}

/// Creation time of this process.
#[cfg(windows)]
fn Windows_Current_Created_At() -> Option<u64> {
	// SAFETY: GetCurrentProcess returns a valid pseudo handle for this process.
	let Current = unsafe { GetCurrentProcess() };

	Windows_Creation_Time(Current)
}

/// Whether an open process is still running.
#[cfg(windows)]
fn Windows_Is_Alive(PID: u32) -> bool {
	// SAFETY: OpenProcess returns an owned handle or null.
	let Process = unsafe {
		OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE, 0, PID)
	};

	if Process.is_null() {
		return Windows_Last_Error() == ERROR_ACCESS_DENIED;
	}

	// SAFETY: the handle is valid and owned.
	let Wait = unsafe { WaitForSingleObject(Process, 0) };

	// SAFETY: the handle is valid and not used again.
	unsafe {
		CloseHandle(Process);
	}

	Wait == WAIT_TIMEOUT
}

/// Snapshot of `(PID, Parent_PID)` rows for every process on the machine.
#[cfg(windows)]
fn Windows_Process_Rows() -> Vec<(u32, u32)> {
	// SAFETY: CreateToolhelp32Snapshot returns an owned handle or
	// INVALID_HANDLE_VALUE.
	let Snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };

	if Snapshot as isize == -1 {
		return Vec::new();
	}

	// SAFETY: PROCESSENTRY32W is a plain-old-data struct; zero is a valid
	// starting state before dwSize is set.
	let mut Entry: Process_Entry = unsafe { std::mem::zeroed() };

	Entry.dwSize = std::mem::size_of::<Process_Entry>() as u32;

	let mut Rows = Vec::new();

	// SAFETY: Snapshot is valid and Entry is a writable PROCESSENTRY32W.
	let First = unsafe { Process32FirstW(Snapshot, &mut Entry) };

	if First != 0 {
		loop {
			Rows.push((Entry.th32ProcessID, Entry.th32ParentProcessID));

			// SAFETY: Snapshot and Entry remain valid across iterations.
			if unsafe { Process32NextW(Snapshot, &mut Entry) } == 0 {
				break;
			}
		}
	}

	Windows_Close_Handle(Snapshot as usize);

	Rows
}

/// Terminates `PID` and all of its descendants via `TerminateProcess`.
#[cfg(windows)]
fn Windows_Terminate_Tree(PID: u32) -> usize {
	if PID == 0 || PID == std::process::id() {
		return 0;
	}

	let Descendants = Collect_Descendants(&Windows_Process_Rows(), PID);

	let mut Count = 0usize;

	// Descendants are collected root-first, so reverse order terminates leaves
	// before the processes that could respawn them; the root is terminated
	// last.
	for &Child in Descendants.iter().rev() {
		if Windows_Terminate_PID(Child) {
			Count += 1;
		}
	}

	if Windows_Terminate_PID(PID) {
		Count += 1;
	}

	Count
}

/// Terminates one process and waits up to one second for it to exit.
#[cfg(windows)]
fn Windows_Terminate_PID(PID: u32) -> bool {
	if PID == 0 || PID == std::process::id() {
		return false;
	}

	// SAFETY: OpenProcess returns an owned handle or null.
	let Process =
		unsafe { OpenProcess(PROCESS_TERMINATE | SYNCHRONIZE, 0, PID) };

	if Process.is_null() {
		return false;
	}

	// SAFETY: the handle is valid and owned.
	let Killed = unsafe { TerminateProcess(Process, 1) } != 0;

	if Killed {
		// SAFETY: the handle remains valid until closed below.
		unsafe {
			WaitForSingleObject(Process, 1_000);
		}
	}

	// SAFETY: the handle is valid and not used again.
	unsafe {
		CloseHandle(Process);
	}

	Killed
}

/// Resolves listening PIDs for `Port` from the Windows TCP owner tables.
#[cfg(windows)]
fn Windows_Listener_PIDs(Port: u16) -> Vec<u32> {
	let mut Rows = Vec::new();

	Rows.extend(Windows_TCP_Rows(AF_INET));

	Rows.extend(Windows_TCP_Rows(AF_INET6));

	Select_Listener_PIDs(&Rows, Port)
}

/// Reads one IPv4 or IPv6 `TCP_TABLE_OWNER_PID_LISTENER` table.
#[cfg(windows)]
fn Windows_TCP_Rows(Family: u32) -> Vec<(u16, u32, u32)> {
	let mut Size = 0u32;

	// SAFETY: a null table with zero size asks for the required buffer size.
	let First = unsafe {
		GetExtendedTcpTable(
			std::ptr::null_mut(),
			&mut Size,
			0,
			Family,
			TCP_TABLE_OWNER_PID_LISTENER,
			0,
		)
	};

	if First != ERROR_INSUFFICIENT_BUFFER && First != 0 {
		return Vec::new();
	}

	if Size == 0 {
		Size = 64 * 1024;
	}

	// Word-sized allocation keeps the table aligned for the u32 header/rows.
	let Words = ((Size as usize).div_ceil(4)).max(16) + 64;

	let mut Buffer = vec![0u32; Words];

	let mut Length = (Buffer.len() * 4) as u32;

	// SAFETY: Buffer is writable for Length bytes.
	let Status = unsafe {
		GetExtendedTcpTable(
			Buffer.as_mut_ptr().cast(),
			&mut Length,
			0,
			Family,
			TCP_TABLE_OWNER_PID_LISTENER,
			0,
		)
	};

	if Status != 0 || Length < 4 {
		return Vec::new();
	}

	let Base = Buffer.as_ptr() as *const u8;

	// SAFETY: the table header is one u32 and Length >= 4.
	let Count =
		unsafe { std::ptr::read_unaligned(Base.cast::<u32>()) } as usize;

	let (Row_Size, Port_Offset, State_Offset, PID_Offset) = if Family == AF_INET
	{
		(24usize, 8usize, 0usize, 20usize)
	} else {
		(56usize, 20usize, 48usize, 52usize)
	};

	let Available = (Length as usize).saturating_sub(4) / Row_Size;

	let mut Rows = Vec::with_capacity(Count.min(Available));

	for Index in 0..Count.min(Available) {
		let Offset = 4 + Index * Row_Size;

		// SAFETY: the offset lies inside the returned table for every row.
		let Local_Port = unsafe {
			std::ptr::read_unaligned(
				Base.add(Offset + Port_Offset).cast::<u32>(),
			)
		};

		// SAFETY: same row bounds as above.
		let State = unsafe {
			std::ptr::read_unaligned(
				Base.add(Offset + State_Offset).cast::<u32>(),
			)
		};

		// SAFETY: same row bounds as above.
		let PID = unsafe {
			std::ptr::read_unaligned(
				Base.add(Offset + PID_Offset).cast::<u32>(),
			)
		};

		Rows.push((Port_From_Network_Order(Local_Port), State, PID));
	}

	Rows
}

/// The `PROCESS_COMMAND_LINE_INFORMATION` information class.
#[cfg(windows)]
const PROCESS_COMMAND_LINE_INFORMATION: u32 = 60;

/// `NTSTATUS` for a buffer that is too small for the requested information.
#[cfg(windows)]
const STATUS_INFO_LENGTH_MISMATCH: i32 = 0xC000_0004u32 as i32;

/// `NTSTATUS` for a buffer too small for the returned structure.
#[cfg(windows)]
const STATUS_BUFFER_TOO_SMALL: i32 = 0xC000_0023u32 as i32;

/// `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`: closing the last job handle kills
/// every process still associated with the job.
#[cfg(windows)]
const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x0000_2000;

/// `JobObjectExtendedLimitInformation` information class.
#[cfg(windows)]
const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS: u32 = 9;

/// `PROCESS_SET_QUOTA` access right.
#[cfg(windows)]
const PROCESS_SET_QUOTA: u32 = 0x0100;

/// `PROCESS_TERMINATE` access right.
#[cfg(windows)]
const PROCESS_TERMINATE: u32 = 0x0001;

/// `PROCESS_QUERY_LIMITED_INFORMATION` access right.
#[cfg(windows)]
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

/// `SYNCHRONIZE` access right.
#[cfg(windows)]
const SYNCHRONIZE: u32 = 0x0010_0000;

/// `TH32CS_SNAPPROCESS` snapshot flag.
#[cfg(windows)]
const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;

/// `ERROR_INSUFFICIENT_BUFFER` from `GetExtendedTcpTable`.
#[cfg(windows)]
const ERROR_INSUFFICIENT_BUFFER: u32 = 122;

/// `ERROR_ACCESS_DENIED`, used as evidence a process exists when `OpenProcess`
/// refuses access.
#[cfg(windows)]
const ERROR_ACCESS_DENIED: u32 = 5;

/// `WaitForSingleObject` result for an exited object.
#[cfg(windows)]
const WAIT_TIMEOUT: u32 = 0x0000_0102;

/// `AF_INET` address family.
#[cfg(windows)]
const AF_INET: u32 = 2;

/// `AF_INET6` address family.
#[cfg(windows)]
const AF_INET6: u32 = 23;

/// `TCP_TABLE_OWNER_PID_LISTENER` table class.
#[cfg(windows)]
const TCP_TABLE_OWNER_PID_LISTENER: u32 = 3;

/// `JOBOBJECT_BASIC_LIMIT_INFORMATION` layout from the Windows SDK.
#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Job_Basic_Limit_Information {
	PerProcessUserTimeLimit: i64,

	PerJobUserTimeLimit: i64,

	LimitFlags: u32,

	MinimumWorkingSetSize: usize,

	MaximumWorkingSetSize: usize,

	ActiveProcessLimit: u32,

	Affinity: usize,

	PriorityClass: u32,

	SchedulingClass: u32,
}

/// `IO_COUNTERS` layout from the Windows SDK.
#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Job_IO_Counters {
	ReadOperationCount: u64,

	WriteOperationCount: u64,

	OtherOperationCount: u64,

	ReadTransferCount: u64,

	WriteTransferCount: u64,

	OtherTransferCount: u64,
}

/// `JOBOBJECT_EXTENDED_LIMIT_INFORMATION` layout from the Windows SDK.
#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Job_Extended_Limit_Information {
	BasicLimitInformation: Job_Basic_Limit_Information,

	IOInfo: Job_IO_Counters,

	ProcessMemoryLimit: usize,

	JobMemoryLimit: usize,

	PeakProcessMemoryUsed: usize,

	PeakJobMemoryUsed: usize,
}

/// `FILETIME` layout from the Windows SDK.
#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct File_Time {
	dwLowDateTime: u32,

	dwHighDateTime: u32,
}

/// `UNICODE_STRING` layout from the Windows SDK.
#[cfg(windows)]
#[repr(C)]
struct Unicode_String {
	Length: u16,

	MaximumLength: u16,

	Buffer: *mut u16,
}

/// `PROCESSENTRY32W` layout from the Windows SDK.
#[cfg(windows)]
#[repr(C)]
struct Process_Entry {
	dwSize: u32,

	cntUsage: u32,

	th32ProcessID: u32,

	th32DefaultHeapID: usize,

	th32ModuleID: u32,

	cntThreads: u32,

	th32ParentProcessID: u32,

	pcPriClassBase: i32,

	dwFlags: u32,

	szExeFile: [u16; 260],
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {

	fn CreateJobObjectW(
		lpJobAttributes: *mut std::ffi::c_void,

		lpName: *const u16,
	) -> *mut std::ffi::c_void;

	fn SetInformationJobObject(
		hJob: *mut std::ffi::c_void,

		JobObjectInformationClass: u32,

		lpJobObjectInformation: *const std::ffi::c_void,

		cbJobObjectInformationLength: u32,
	) -> i32;

	fn AssignProcessToJobObject(
		hJob: *mut std::ffi::c_void,

		hProcess: *mut std::ffi::c_void,
	) -> i32;

	fn TerminateJobObject(hJob: *mut std::ffi::c_void, uExitCode: u32) -> i32;

	fn CloseHandle(hObject: *mut std::ffi::c_void) -> i32;

	fn GetLastError() -> u32;

	fn OpenProcess(
		dwDesiredAccess: u32,

		bInheritHandle: i32,

		dwProcessId: u32,
	) -> *mut std::ffi::c_void;

	fn TerminateProcess(hProcess: *mut std::ffi::c_void, uExitCode: u32)
	-> i32;

	fn WaitForSingleObject(
		hHandle: *mut std::ffi::c_void,

		dwMilliseconds: u32,
	) -> u32;

	fn GetProcessTimes(
		hProcess: *mut std::ffi::c_void,

		lpCreationTime: *mut File_Time,

		lpExitTime: *mut File_Time,

		lpKernelTime: *mut File_Time,

		lpUserTime: *mut File_Time,
	) -> i32;

	fn QueryFullProcessImageNameW(
		hProcess: *mut std::ffi::c_void,

		dwFlags: u32,

		lpExeName: *mut u16,

		lpdwSize: *mut u32,
	) -> i32;

	fn CreateToolhelp32Snapshot(
		dwFlags: u32,

		th32ProcessID: u32,
	) -> *mut std::ffi::c_void;

	fn Process32FirstW(
		hSnapshot: *mut std::ffi::c_void,

		lppe: *mut Process_Entry,
	) -> i32;

	fn Process32NextW(
		hSnapshot: *mut std::ffi::c_void,

		lppe: *mut Process_Entry,
	) -> i32;

	fn GetCurrentProcess() -> *mut std::ffi::c_void;
}

#[cfg(windows)]
#[link(name = "ntdll")]
unsafe extern "system" {

	fn NtQueryInformationProcess(
		ProcessHandle: *mut std::ffi::c_void,

		ProcessInformationClass: u32,

		ProcessInformation: *mut std::ffi::c_void,

		ProcessInformationLength: u32,

		ReturnLength: *mut u32,
	) -> i32;
}

#[cfg(windows)]
#[link(name = "iphlpapi")]
unsafe extern "system" {

	fn GetExtendedTcpTable(
		pTcpTable: *mut std::ffi::c_void,

		pdwSize: *mut u32,

		bOrder: i32,

		ulAf: u32,

		TableClass: u32,

		Reserved: u32,
	) -> u32;
}

/// Maps a failed Unix `kill(..., 0)` probe error to liveness.
///
/// `EPERM` means the target exists but belongs to another user and is alive;
/// `ESRCH` means no such process or process group and is dead; any other error
/// leaves liveness unknown and is conservatively reported alive.
#[cfg(unix)]
pub fn Unix_Is_Alive_From_Error(Error: i32) -> bool {
	if Error == libc::EPERM {
		return true;
	}

	if Error == libc::ESRCH {
		return false;
	}

	true
}

/// Probes a Unix PID or negative process-group ID with signal `0`.
#[cfg(unix)]
fn Unix_Probe_Alive(Target: i32) -> bool {
	// SAFETY: signal 0 only probes existence of a plain integer target.
	if unsafe { libc::kill(Target, 0) } == 0 {
		return true;
	}

	let Error = std::io::Error::last_os_error().raw_os_error().unwrap_or(-1);

	Unix_Is_Alive_From_Error(Error)
}

/// Whether `PID` still names a live Unix process.
#[cfg(unix)]
fn Unix_Is_Alive(PID: u32) -> bool {
	if PID == 0 {
		return false;
	}

	Unix_Probe_Alive(PID as i32)
}

/// Terminates the Unix process group/PID and its descendants with `SIGTERM`,
/// waits up to `Grace`, then sends `SIGKILL`.
#[cfg(unix)]
fn Unix_Terminate_Tree(PID: u32, Grace: Duration) -> usize {
	if PID == 0 || PID == std::process::id() {
		return 0;
	}

	let mut Targets = Unix_Descendants_Of(PID);

	Targets.push(PID);

	// A negative PID addresses the process group led by `PID`; when `PID` is
	// not a group leader the call fails with ESRCH and only the direct PIDs
	// below are signalled.
	let Group = -(PID as i32);

	let Group_Valid = Unix_Probe_Alive(Group);

	if Group_Valid {
		// SAFETY: plain integer signal to the target's own process group.
		unsafe {
			libc::kill(Group, libc::SIGTERM);
		}
	}

	for &Target in Targets.iter().rev() {
		// SAFETY: plain integer signal to a target PID.
		unsafe {
			libc::kill(Target as i32, libc::SIGTERM);
		}
	}

	let Deadline = std::time::Instant::now() + Grace;

	loop {
		let Alive = Targets.iter().any(|&Target| Unix_Is_Alive(Target))
			|| (Group_Valid && Unix_Probe_Alive(Group));

		if !Alive || std::time::Instant::now() >= Deadline {
			break;
		}

		std::thread::sleep(Duration::from_millis(10));
	}

	if Group_Valid {
		// SAFETY: plain integer SIGKILL to the target's own process group.
		unsafe {
			libc::kill(Group, libc::SIGKILL);
		}
	}

	for &Target in Targets.iter().rev() {
		// SAFETY: plain integer SIGKILL to a target PID.
		unsafe {
			libc::kill(Target as i32, libc::SIGKILL);
		}
	}

	Targets.len()
}

/// Descendant PIDs of `PID` on Linux, from `/proc/<pid>/stat` parent fields.
#[cfg(target_os = "linux")]
fn Unix_Descendants_Of(PID: u32) -> Vec<u32> {
	let mut Rows = Vec::new();

	if let Ok(Processes) = std::fs::read_dir("/proc") {
		for Process in Processes.flatten() {
			let Name = Process.file_name();

			let Some(Text) = Name.to_str() else {
				continue;
			};

			let Ok(Child) = Text.parse::<u32>() else {
				continue;
			};

			if let Ok(Stat) =
				std::fs::read_to_string(Process.path().join("stat"))
			{
				if let Some(Close) = Stat.rfind(')') {
					let Rest: Vec<&str> =
						Stat[Close + 1..].split_whitespace().collect();

					if let Some(Parent) =
						Rest.get(1).and_then(|Value| Value.parse::<u32>().ok())
					{
						Rows.push((Child, Parent));
					}
				}
			}
		}
	}

	Collect_Descendants(&Rows, PID)
}

/// Descendant PIDs are not enumerated on non-Linux Unix platforms.
#[cfg(all(unix, not(target_os = "linux")))]
fn Unix_Descendants_Of(PID: u32) -> Vec<u32> {
	let _ = PID;

	Vec::new()
}

/// Reads image, command line and creation time from `/proc/<pid>`.
#[cfg(target_os = "linux")]
fn Unix_Observe(PID: u32) -> Observed {
	if PID == 0 {
		return Observed::Missing(PID);
	}

	let Root = format!("/proc/{PID}");

	let Image = std::fs::read_link(format!("{Root}/exe"))
		.ok()
		.map(|Path| Path.to_string_lossy().into_owned())
		.or_else(|| {
			std::fs::read_to_string(format!("{Root}/comm"))
				.ok()
				.map(|Text| Text.trim().to_string())
		});

	let Command_Line = std::fs::read(format!("{Root}/cmdline"))
		.ok()
		.map(|Bytes| {
			String::from_utf8_lossy(&Bytes)
				.replace('\0', " ")
				.trim()
				.to_string()
		})
		.filter(|Text| !Text.is_empty());

	let Created_At = Linux_Process_Created_At(PID);

	Observed { PID, Image, Command_Line, Created_At }
}

/// Reads a Linux process start time from `/proc/<pid>/stat` plus
/// `/proc/stat` `btime`.
#[cfg(target_os = "linux")]
fn Linux_Process_Created_At(PID: u32) -> Option<u64> {
	let Stat = std::fs::read_to_string(format!("/proc/{PID}/stat")).ok()?;

	let Close = Stat.rfind(')')?;

	let Rest: Vec<&str> = Stat[Close + 1..].split_whitespace().collect();

	// Field 3 is state (index 0 after `)`), so field 22 (starttime) is index
	// 19.
	let Start_Ticks = Rest.get(19)?.parse::<u64>().ok()?;

	let System = std::fs::read_to_string("/proc/stat").ok()?;

	let Boot_Seconds = System
		.lines()
		.find_map(|Line| Line.strip_prefix("btime "))
		.and_then(|Value| Value.trim().parse::<u64>().ok())?;

	// SAFETY: sysconf(_SC_CLK_TCK) is a pure system query with no pointers.
	let Ticks_Per_Second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };

	let Ticks_Per_Second =
		if Ticks_Per_Second > 0 { Ticks_Per_Second as u64 } else { 100 };

	Some(
		Boot_Seconds.saturating_mul(1_000).saturating_add(
			Start_Ticks.saturating_mul(1_000) / Ticks_Per_Second,
		),
	)
}

/// Resolves listening PIDs on Linux from `/proc/net/tcp{,6}` socket inodes
/// matched against `/proc/<pid>/fd` links.
#[cfg(target_os = "linux")]
fn Linux_Listener_PIDs(Port: u16) -> Vec<u32> {
	let mut Inodes = BBTreeSet::new();

	for Table in ["/proc/net/tcp", "/proc/net/tcp6"] {
		let Ok(Text) = std::fs::read_to_string(Table) else {
			continue;
		};

		for Line in Text.lines().skip(1) {
			let Fields: Vec<&str> = Line.split_whitespace().collect();

			if Fields.len() < 10 {
				continue;
			}

			let Some((_, Port_Hex)) = Fields[1].rsplit_once(':') else {
				continue;
			};

			let Ok(Local_Port) = u16::from_str_radix(Port_Hex, 16) else {
				continue;
			};

			if Local_Port != Port || !Fields[3].eq_ignore_ascii_case("0A") {
				continue;
			}

			if let Ok(Inode) = Fields[9].parse::<u64>() {
				Inodes.insert(Inode);
			}
		}
	}

	if Inodes.is_empty() {
		return Vec::new();
	}

	let mut PIDs = BBTreeSet::new();

	let Ok(Processes) = std::fs::read_dir("/proc") else {
		return Vec::new();
	};

	for Process in Processes.flatten() {
		let Name = Process.file_name();

		let Some(Text) = Name.to_str() else {
			continue;
		};

		let Ok(PID) = Text.parse::<u32>() else {
			continue;
		};

		let Ok(Handles) = std::fs::read_dir(Process.path().join("fd")) else {
			continue;
		};

		for Handle in Handles.flatten() {
			if let Ok(Target) = std::fs::read_link(Handle.path()) {
				let Target = Target.to_string_lossy();

				if let Some(Rest) = Target.strip_prefix("socket:[") {
					if let Some(Inode) = Rest
						.strip_suffix(']')
						.and_then(|Value| Value.parse::<u64>().ok())
					{
						if Inodes.contains(&Inode) {
							PIDs.insert(PID);

							break;
						}
					}
				}
			}
		}
	}

	PIDs.into_iter().collect()
}

#[cfg(test)]
mod Test {
	use super::*;

	fn Expected_Node() -> Expected {
		Expected {
			Image: String::from("node.exe"),

			Command_Line_Fragments: vec![String::from("bootstrap-cocoon.js")],

			Created_Before: 1_000_000,
		}
	}

	fn Observed_Stale() -> Observed {
		Observed {
			PID: 4242,

			Image: Some(String::from(r"C:\Program Files\nodejs\node.exe")),

			Command_Line: Some(String::from(
				"\"C:\\Program Files\\nodejs\\node.exe\" \"C:\\Land\\bootstrap-cocoon.js\"",
			)),

			Created_At: Some(500_000),
		}
	}

	#[test]
	fn Classify_Accepts_Only_A_Verified_Older_Owner() {
		assert_eq!(
			Classify(&Observed_Stale(), &Expected_Node(), 100, true),
			Verdict::Stale
		);

		assert!(Verdict::Stale.Is_Stale());

		assert_eq!(Verdict::Stale.Label(), "Stale");
	}

	#[test]
	fn Classify_Refuses_Self_And_Unverified_Or_Foreign_Shape() {
		let Expected = Expected_Node();

		let mut Self_Process = Observed_Stale();

		Self_Process.PID = 100;

		assert_eq!(
			Classify(&Self_Process, &Expected, 100, true),
			Verdict::Self_Process
		);

		let Mutations: [(&str, fn(&mut Observed), Verdict); 7] = [
			("missing image", |Value| Value.Image = None, Verdict::Unverified),
			(
				"missing command line",
				|Value| Value.Command_Line = None,
				Verdict::Unverified,
			),
			(
				"missing creation time",
				|Value| Value.Created_At = None,
				Verdict::Unverified,
			),
			(
				"foreign image",
				|Value| {
					Value.Image =
						Some(String::from(r"C:\Windows\System32\svchost.exe"))
				},
				Verdict::Foreign_Image,
			),
			(
				"foreign command line",
				|Value| {
					Value.Command_Line = Some(String::from(
						"\"C:\\Program Files\\nodejs\\node.exe\" server.js",
					))
				},
				Verdict::Foreign_Command_Line,
			),
			(
				"newer than bound",
				|Value| Value.Created_At = Some(1_000_000),
				Verdict::Newer_Than_Bound,
			),
			(
				"later than bound",
				|Value| Value.Created_At = Some(1_000_001),
				Verdict::Newer_Than_Bound,
			),
		];

		for (Name, Mutate, Wanted) in Mutations {
			let mut Candidate = Observed_Stale();

			Mutate(&mut Candidate);

			assert_eq!(
				Classify(&Candidate, &Expected, 100, true),
				Wanted,
				"{Name}"
			);
		}

		let Empty = Expected {
			Image: String::new(),

			Command_Line_Fragments: Vec::new(),

			Created_Before: 1_000_000,
		};

		assert_eq!(
			Classify(&Observed_Stale(), &Empty, 100, true),
			Verdict::Unverified
		);
	}

	#[test]
	fn Classify_Folds_Case_Only_When_Requested() {
		let mut Upper = Observed_Stale();

		Upper.Image = Some(String::from(r"C:\NODEJS\NODE.EXE"));

		Upper.Command_Line =
			Some(String::from("\"C:\\nodejs\\NODE.EXE\" BOOTSTRAP-COCOON.JS"));

		assert_eq!(
			Classify(&Upper, &Expected_Node(), 100, true),
			Verdict::Stale
		);

		assert_eq!(
			Classify(&Upper, &Expected_Node(), 100, false),
			Verdict::Foreign_Image
		);
	}

	#[test]
	fn Match_Image_By_Basename_Only() {
		assert!(Image_Matches(
			"node.exe",
			r"C:\Program Files\nodejs\node.exe",
			true
		));

		assert!(Image_Matches("/usr/bin/node", "node", false));

		assert!(Image_Matches("node.exe", "NODE.EXE", true));

		assert!(!Image_Matches("node.exe", "NODE.EXE", false));

		assert!(!Image_Matches("node.exe", "node", true));

		assert!(!Image_Matches("", "node.exe", true));

		assert!(!Image_Matches("node.exe", "", true));
	}

	#[test]
	fn Match_Command_Line_Requiring_Every_Non_Empty_Fragment() {
		let Fragments = vec![
			String::from("bootstrap-cocoon.js"),
			String::from("--inspect"),
			String::new(),
		];

		assert!(Command_Line_Matches(
			"node BOOTSTRAP-COCOON.JS --inspect=0",
			&Fragments,
			true
		));

		assert!(!Command_Line_Matches(
			"node BOOTSTRAP-COCOON.JS",
			&Fragments,
			true
		));

		assert!(!Command_Line_Matches(
			"node BOOTSTRAP-COCOON.JS --inspect=0",
			&Fragments,
			false
		));

		assert!(Command_Line_Matches("anything", &[String::new()], false));
	}

	#[test]
	fn Decode_Network_Order_Port() {
		// 50052 == 0xC384; its network-order bytes read as a little-endian u32
		// are 0x000084C3.
		assert_eq!(Port_From_Network_Order(0x0000_84C3), 50_052);

		assert_eq!(Port_From_Network_Order(0x0000_5000), 80);

		assert_eq!(Port_From_Network_Order(0xFFFF_0100), 1);
	}

	#[test]
	fn Select_Listener_PIDs_Filtering_Port_State_Zero_And_Duplicates() {
		let Entries = [
			(50_052u16, 2u32, 70u32),
			(50_052, 2, 70),
			(50_052, 2, 60),
			(50_052, 1, 80),
			(50_052, 2, 0),
			(50_051, 2, 90),
		];

		assert_eq!(Select_Listener_PIDs(&Entries, 50_052), vec![60, 70]);

		assert!(Select_Listener_PIDs(&Entries, 1234).is_empty());
	}

	#[test]
	fn Collect_Descendants_Without_Cycles() {
		let Rows = [
			(10, 1),
			(11, 10),
			(12, 10),
			(13, 11),
			(14, 99),
			(15, 15),
			(16, 15),
		];

		let Descendants = Collect_Descendants(&Rows, 10);

		let Unique: BBTreeSet<u32> = Descendants.iter().copied().collect();

		assert_eq!(Unique, BBTreeSet::from([11, 12, 13]));

		assert_eq!(Descendants.len(), 3);

		assert!(!Descendants.contains(&10));

		assert!(!Descendants.contains(&14));

		assert!(!Descendants.contains(&15));

		assert_eq!(Collect_Descendants(&Rows, 99), vec![14]);

		assert_eq!(Collect_Descendants(&Rows, 15), vec![16]);

		assert!(Collect_Descendants(&Rows, 1234).is_empty());
	}

	#[test]
	fn Convert_File_Time_To_Epoch_Milliseconds() {
		assert_eq!(File_Time_To_Unix_Millis(0), None);

		assert_eq!(File_Time_To_Unix_Millis(WINDOWS_EPOCH_DIFFERENCE), Some(0));

		assert_eq!(
			File_Time_To_Unix_Millis(WINDOWS_EPOCH_DIFFERENCE + 15_000),
			Some(1)
		);

		assert_eq!(
			File_Time_To_Unix_Millis(WINDOWS_EPOCH_DIFFERENCE + 12_345_678_900),
			Some(1_234_567)
		);
	}

	#[test]
	fn Refuse_Attach_For_PID_Zero() {
		assert!(
			Lease::Attach(0, Policy::Owned, Duration::from_millis(10)).is_err()
		);

		assert!(
			Lease::Attach(0, Policy::Detached, Duration::from_millis(10))
				.is_err()
		);
	}

	#[test]
	fn Hold_Replace_Release_And_Release_All_Registry_Entries() {
		// Names are unique to this test process.
		let Detached_One = Lease::Attach(
			std::process::id(),
			Policy::Detached,
			Duration::from_millis(10),
		)
		.expect("detached lease");

		assert!(Registry::Hold("hosted-test-one", Detached_One).is_none());

		assert!(Registry::Has("hosted-test-one"));

		assert_eq!(Registry::PID("hosted-test-one"), Some(std::process::id()));

		let Detached_Two = Lease::Attach(
			std::process::id(),
			Policy::Detached,
			Duration::from_millis(10),
		)
		.expect("replacement detached lease");

		let Previous = Registry::Hold("hosted-test-one", Detached_Two);

		assert!(Previous.is_some());

		drop(Previous);

		assert!(Registry::Release("hosted-test-one"));

		assert!(!Registry::Release("hosted-test-one"));

		assert!(!Registry::Has("hosted-test-one"));

		let Another = Lease::Attach(
			std::process::id(),
			Policy::Detached,
			Duration::from_millis(10),
		)
		.expect("detached lease");

		Registry::Hold("hosted-test-two", Another);

		let Guarded = Lease::Attach(
			std::process::id(),
			Policy::Detached,
			Duration::from_millis(10),
		)
		.expect("detached lease");

		Registry::Hold("hosted-test-pid", Guarded);

		assert!(!Registry::Release_PID(
			"hosted-test-pid",
			std::process::id() + 1
		));

		assert!(Registry::Has("hosted-test-pid"));

		assert!(Registry::Release_PID("hosted-test-pid", std::process::id()));

		assert!(!Registry::Has("hosted-test-pid"));

		assert_eq!(Registry::Release_All(), 1);

		assert_eq!(Registry::Release_All(), 0);
	}

	#[test]
	fn Install_Exit_Hook_Idempotently() {
		Install_Exit_Hook();

		Install_Exit_Hook();

		Install_Exit_Hook();
	}

	#[cfg(windows)]
	fn Windows_Script_Command(Script: &str) -> std::process::Child {
		std::process::Command::new("powershell")
			.args([
				"-NoProfile",
				"-NonInteractive",
				"-WindowStyle",
				"Hidden",
				"-Command",
				Script,
			])
			.stdin(std::process::Stdio::null())
			.stdout(std::process::Stdio::null())
			.stderr(std::process::Stdio::null())
			.spawn()
			.expect("spawn powershell helper")
	}

	#[cfg(windows)]
	fn Windows_Sleep_Command(Marker: &str) -> std::process::Child {
		Windows_Script_Command(&format!("Start-Sleep -Seconds 30 # {Marker}"))
	}

	#[cfg(windows)]
	fn Wait_Dead(PID: u32) -> bool {
		let Deadline = std::time::Instant::now() + Duration::from_secs(5);

		loop {
			if !Is_Alive(PID) {
				return true;
			}

			if std::time::Instant::now() >= Deadline {
				return false;
			}

			std::thread::sleep(Duration::from_millis(25));
		}
	}

	/// Polls for at least one descendant of `PID` to appear in the process
	/// snapshot.
	#[cfg(windows)]
	fn Wait_For_Descendants(PID: u32) -> Vec<u32> {
		let Deadline = std::time::Instant::now() + Duration::from_secs(15);

		loop {
			let Descendants = Collect_Descendants(&Windows_Process_Rows(), PID);

			if !Descendants.is_empty() || std::time::Instant::now() >= Deadline
			{
				return Descendants;
			}

			std::thread::sleep(Duration::from_millis(100));
		}
	}

	/// A powershell tree script: the outer shell starts a hidden grandchild and
	/// then sleeps; `Marker` is kept in a trailing comment.
	#[cfg(windows)]
	fn Tree_Marker_Script(Marker: &str) -> String {
		format!(
			"$p = Start-Process -FilePath powershell -ArgumentList \
			 '-NoProfile','-NonInteractive','-Command','Start-Sleep -Seconds 60' \
			 -PassThru -WindowStyle Hidden; [Console]::Out.WriteLine($p.Id); \
			 Start-Sleep -Seconds 60 # {Marker}"
		)
	}

	#[cfg(windows)]
	#[test]
	fn Observe_Windows_Image_Command_Line_And_Creation_Time() {
		let Marker = "Start-Sleep -Seconds 30";

		let mut Child = Windows_Sleep_Command(Marker);

		let PID = Child.id();

		let Observed = Observe(PID);

		assert!(
			Observed
				.Image
				.as_deref()
				.map(|Image| {
					Image.to_ascii_lowercase().ends_with("powershell.exe")
				})
				.unwrap_or(false),
			"image was {:?}",
			Observed.Image
		);

		assert!(
			Observed
				.Command_Line
				.as_deref()
				.map(|Line| Line.contains(Marker))
				.unwrap_or(false),
			"command line was {:?}",
			Observed.Command_Line
		);

		assert!(Observed.Created_At.is_some());

		let Bound =
			Current_Created_At().expect("current process creation time");

		let Expected = Expected {
			Image: String::from("PowerShell.EXE"),

			Command_Line_Fragments: vec![String::from(Marker)],

			Created_Before: Bound,
		};

		// The helper was created after this process, so it is never stale.
		assert_eq!(
			Classify(&Observed, &Expected, std::process::id(), true),
			Verdict::Newer_Than_Bound
		);

		let _ = Child.kill();

		let _ = Child.wait();
	}

	#[cfg(windows)]
	#[test]
	fn Kill_Windows_Child_And_Grandchild_On_Owned_Lease_Drop() {
		let Marker = "owned-lease-marker";

		let mut Child = Windows_Script_Command(&Tree_Marker_Script(Marker));

		let PID = Child.id();

		let Lease =
			Lease::Attach(PID, Policy::Owned, Duration::from_millis(100))
				.expect("owned lease attaches");

		assert!(Lease.Is_Enforced());

		assert_eq!(Lease.PID(), PID);

		let Descendants = Wait_For_Descendants(PID);

		assert!(
			!Descendants.is_empty(),
			"outer powershell should have a grandchild"
		);

		drop(Lease);

		assert!(Wait_Dead(PID), "direct child {PID} survived lease drop");

		for Grandchild in Descendants {
			assert!(
				Wait_Dead(Grandchild),
				"grandchild {Grandchild} survived lease drop"
			);
		}

		let _ = Child.wait();
	}

	#[cfg(windows)]
	#[test]
	fn Terminate_Windows_Tree_Without_A_Job() {
		let Marker = "tree-termination-marker";

		let mut Child = Windows_Script_Command(&Tree_Marker_Script(Marker));

		let PID = Child.id();

		let Descendants = Wait_For_Descendants(PID);

		assert!(
			!Descendants.is_empty(),
			"outer powershell should have a grandchild"
		);

		let Signalled = Terminate_Tree(PID, Duration::from_millis(50));

		assert!(
			Signalled >= 2,
			"expected root and grandchild, got {Signalled}"
		);

		assert!(Wait_Dead(PID), "root {PID} survived Terminate_Tree");

		for Grandchild in Descendants {
			assert!(
				Wait_Dead(Grandchild),
				"grandchild {Grandchild} survived Terminate_Tree"
			);
		}

		let _ = Child.wait();

		// PID 0 and self are refused.
		assert_eq!(Terminate_Tree(0, Duration::from_millis(10)), 0);

		assert_eq!(
			Terminate_Tree(std::process::id(), Duration::from_millis(10)),
			0
		);
	}

	#[cfg(windows)]
	#[test]
	fn Verify_Windows_Listener_Identity_Before_Terminating() {
		// Bind an ephemeral loopback listener in this process to learn a free
		// port, then release it and let a child powershell listen on it.
		let Probe = std::net::TcpListener::bind(("127.0.0.1", 0))
			.expect("bind probe listener");

		let Port = Probe.local_addr().expect("probe address").port();

		drop(Probe);

		let Marker = "stale-sweep-marker";

		let Script = format!(
			"$l = [System.Net.Sockets.TcpListener]::new(\
			 [System.Net.IPAddress]::Loopback, {Port}); $l.Start(); \
			 Start-Sleep -Seconds 60 # {Marker}"
		);

		let mut Child = Windows_Script_Command(&Script);

		let PID = Child.id();

		// Wait for the child listener to appear in the owner table.
		let Deadline = std::time::Instant::now() + Duration::from_secs(10);

		loop {
			if Listener_PIDs(Port).contains(&PID) {
				break;
			}

			assert!(
				std::time::Instant::now() < Deadline,
				"child listener on port {Port} did not appear; saw {:?}",
				Listener_PIDs(Port)
			);

			std::thread::sleep(Duration::from_millis(100));
		}

		// A foreign expected image must leave the listener alone.
		let Foreign = Expected {
			Image: String::from("node.exe"),

			Command_Line_Fragments: vec![String::from(Marker)],

			Created_Before: u64::MAX,
		};

		let Refused = Sweep_Listener(Port, &Foreign, Duration::from_millis(50));

		let Refused_Candidate = Refused
			.Candidates
			.iter()
			.find(|Candidate| Candidate.PID == PID)
			.expect("listener candidate reported");

		assert_eq!(Refused_Candidate.Verdict, Verdict::Foreign_Image);

		assert!(!Refused_Candidate.Terminated);

		assert!(Is_Alive(PID), "foreign-image listener must stay alive");

		// A foreign command line must leave it alone too.
		let Wrong_Command = Expected {
			Image: String::from("powershell.exe"),

			Command_Line_Fragments: vec![String::from("some-other-script.js")],

			Created_Before: u64::MAX,
		};

		let Refused =
			Sweep_Listener(Port, &Wrong_Command, Duration::from_millis(50));

		let Refused_Candidate = Refused
			.Candidates
			.iter()
			.find(|Candidate| Candidate.PID == PID)
			.expect("listener candidate reported");

		assert_eq!(Refused_Candidate.Verdict, Verdict::Foreign_Command_Line);

		assert!(Is_Alive(PID), "foreign-command-line listener must stay alive");

		// A creation bound older than the child refuses it as newer.
		let Too_Old = Expected {
			Image: String::from("powershell.exe"),

			Command_Line_Fragments: vec![String::from(Marker)],

			Created_Before: 1,
		};

		let Refused = Sweep_Listener(Port, &Too_Old, Duration::from_millis(50));

		let Refused_Candidate = Refused
			.Candidates
			.iter()
			.find(|Candidate| Candidate.PID == PID)
			.expect("listener candidate reported");

		assert_eq!(Refused_Candidate.Verdict, Verdict::Newer_Than_Bound);

		assert!(Is_Alive(PID), "newer listener must stay alive");

		// The full verified identity terminates the stale listener tree.
		let Verified = Expected {
			Image: String::from("powershell.exe"),

			Command_Line_Fragments: vec![String::from(Marker)],

			Created_Before: u64::MAX,
		};

		let Swept = Sweep_Listener(Port, &Verified, Duration::from_millis(100));

		let Swept_Candidate = Swept
			.Candidates
			.iter()
			.find(|Candidate| Candidate.PID == PID)
			.expect("listener candidate reported");

		assert_eq!(Swept_Candidate.Verdict, Verdict::Stale);

		assert!(Swept_Candidate.Terminated);

		assert!(Wait_Dead(PID), "verified stale listener {PID} survived sweep");

		let _ = Child.wait();
	}

	use std::time::Duration;

	/// Contract law rows: descendant additivity, unknown-root absence and the
	/// closed status family.
	#[test]
	fn Emit_Held_Law_Rows_For_Descendant_Additivity_And_Absence() {
		let mut Rows = Carrier::Contract_Law_Rows();

		Rows.push(Carrier::Verify_Measurement_Additivity(
			Collect_Descendants(&[(10u32, 1u32), (11, 10), (12, 10)], 10).len(),
			2usize,
			"descendants count adds child rows",
		));

		Rows.push(Carrier::Verify_Absence(
			Collect_Descendants(&[(10u32, 1u32)], 1234).first().copied(),
			"unknown root has no descendants",
		));

		assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
	}
}

use std::{sync::Once, time::Duration};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
