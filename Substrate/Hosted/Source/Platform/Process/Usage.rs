//! # Hosted::Platform::Process::Usage: own-process and child CPU time and peak working set
//!
//! ## Contract
//!
//! - `Read() -> Usage`: returns the calling process's accumulated CPU time
//!   (user plus kernel, whole milliseconds) and peak resident memory (bytes)
//!   when the platform exposes them; unsupported fields are `None`.
//! - `Read_Children() -> Usage`: returns the aggregate CPU time and peak
//!   resident memory of reaped child processes when the platform exposes it
//!   (Unix `getrusage(RUSAGE_CHILDREN)`; `None` fields where no process-wide
//!   aggregate exists). CPU is cumulative, so callers subtract two snapshots;
//!   peak is the high-water mark across reaped children, not an isolated
//!   per-child peak.
//! - `Read_Job(Job) -> Usage`: Windows only; returns the aggregate CPU time and
//!   peak working set of every process assigned to the job object, including
//!   terminated descendants. Other targets return `None` fields.
//! - `Subtract(Before, After) -> Usage`: saturating CPU delta between two
//!   snapshots and the later high-water peak; `None` stays `None`.
//! - `Wait_Child(&mut Child) -> io::Result<(ExitStatus, Usage)>`: waits for one
//!   child and returns its usage: Windows attaches a temporary owned job lease
//!   and reads job accounting (falling back to the child handle), Unix takes a
//!   `Read_Children` snapshot around the wait, and other targets return `None`
//!   fields. The wait and exit status are returned unchanged.
//! - `Usage.CPU_Millis` is cumulative since process start, so callers compute a
//!   stage delta by subtracting two snapshots. `Usage.Peak_Memory_Bytes` is the
//!   process high-water mark since process start.
//! - Windows reads `GetProcessTimes` and `K32GetProcessMemoryInfo`; Unix reads
//!   `getrusage(RUSAGE_SELF)` (`ru_maxrss` is bytes on macOS and KiB on the
//!   other Unix targets); every other target returns `None` fields.
//!
//! ## Limits
//!
//! - `Read` is own process only; child usage is exposed by `Read_Children`,
//!   `Read_Job` and `Wait_Child` where the platform provides aggregate
//!   accounting.
//! - Unix child CPU includes reaped descendants; its peak is the maximum
//!   resident set of any reaped child, not a sum across concurrent children.
//! - Windows job accounting covers processes assigned after attachment; a
//!   descendant created before assignment is outside the job.
//! - CPU time is cumulative process CPU, not wall time.
//! - Peak memory is a high-water mark, not an isolated per-stage allocation
//!   peak.

/// Process or aggregate child usage snapshot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usage {
	/// Cumulative user plus kernel CPU time in whole milliseconds, when the
	/// platform exposes it.
	pub CPU_Millis: Option<u64>,

	/// Peak resident working set in bytes since process start, when the
	/// platform exposes it.
	pub Peak_Memory_Bytes: Option<u64>,
}

/// Read one own-process usage snapshot.
pub fn Read() -> Usage {
	#[cfg(windows)]
	{
		Windows_Read()
	}

	#[cfg(all(unix, not(target_family = "wasm")))]
	{
		Unix_Read()
	}

	#[cfg(not(any(windows, all(unix, not(target_family = "wasm")))))]
	{
		Usage::default()
	}
}

/// Read the aggregate usage of reaped child processes.
///
/// CPU is cumulative across reaped children; the peak is the high-water mark
/// of any reaped child. Windows has no process-wide child aggregate without a
/// job handle, so both fields are `None` there; `Read_Job` and `Wait_Child`
/// read a specific job instead.
pub fn Read_Children() -> Usage {
	#[cfg(all(unix, not(target_family = "wasm")))]
	{
		Unix_Read_Which(libc::RUSAGE_CHILDREN)
	}

	#[cfg(not(all(unix, not(target_family = "wasm"))))]
	{
		Usage::default()
	}
}

/// Read the aggregate usage accounted to one Windows job object.
///
/// Returns `None` fields when the job handle is zero or the query fails.
#[cfg(windows)]
pub(crate) fn Read_Job(Job: usize) -> Usage {
	if Job == 0 {
		return Usage::default();
	}

	let Handle = Job as *mut std::ffi::c_void;

	let mut Accounting = Job_Basic_Accounting_Information::default();

	let mut Returned = 0u32;

	// SAFETY: `Handle` is an open job handle owned by the caller and
	// `Accounting` is a live writable JOBOBJECT_BASIC_ACCOUNTING_INFORMATION.
	let Accounting_Read = unsafe {
		QueryInformationJobObject(
			Handle,
			JOB_OBJECT_BASIC_ACCOUNTING_INFORMATION_CLASS,
			(&mut Accounting as *mut Job_Basic_Accounting_Information).cast(),
			std::mem::size_of::<Job_Basic_Accounting_Information>() as u32,
			&mut Returned,
		)
	};

	let CPU_Millis = (Accounting_Read != 0).then(|| {
		let Total =
			Accounting.TotalUserTime.saturating_add(Accounting.TotalKernelTime);

		// LARGE_INTEGER counters are 100 ns ticks: 10_000 ticks per ms.
		(Total.max(0) as u64) / 10_000
	});

	let mut Extended =
		super::Native::Windows::Types::Job_Extended_Limit_Information::Struct::default();

	// SAFETY: `Handle` is an open job handle and `Extended` is a live
	// writable JOBOBJECT_EXTENDED_LIMIT_INFORMATION.
	let Extended_Read = unsafe {
		QueryInformationJobObject(
			Handle,

			super::Native::Windows::Constants::JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS::Const,

			(&mut Extended as *mut super::Native::Windows::Types::Job_Extended_Limit_Information::Struct)
				.cast(),

			std::mem::size_of::<super::Native::Windows::Types::Job_Extended_Limit_Information::Struct>() as u32,

			&mut Returned,
		)
	};

	let Peak_Memory_Bytes =
		(Extended_Read != 0).then_some(Extended.PeakJobMemoryUsed as u64);

	Usage { CPU_Millis, Peak_Memory_Bytes }
}

/// Subtract two usage snapshots: saturating CPU delta and the later high-water
/// peak.
pub fn Subtract(Before: Usage, After: Usage) -> Usage {
	Usage {
		CPU_Millis: match (Before.CPU_Millis, After.CPU_Millis) {
			(Some(First), Some(Last)) => Some(Last.saturating_sub(First)),

			_ => None,
		},

		Peak_Memory_Bytes: After.Peak_Memory_Bytes,
	}
}

/// Wait for one child process and return its exit status plus the child usage
/// the platform exposes.
///
/// The wait result is never changed by usage measurement: an unavailable
/// usage reading yields `None` fields. Windows attaches a temporary owned
/// job lease before waiting so aggregate descendant accounting is available;
/// Unix takes a reaped-child snapshot around the wait.
#[cfg(not(target_family = "wasm"))]
pub fn Wait_Child(
	Process: &mut std::process::Child,
) -> std::io::Result<(std::process::ExitStatus, Usage)> {
	#[cfg(windows)]
	{
		let Lease = super::Ownership::Lease::Struct::Attach(
			Process.id(),
			super::Ownership::Policy::Enum::Owned,
			std::time::Duration::from_millis(500),
		)
		.ok();

		let Status = Process.wait()?;

		let mut Child_Usage = match &Lease {
			Some(Lease) => Lease.Usage(),

			None => Usage::default(),
		};

		if Child_Usage.CPU_Millis.is_none()
			&& Child_Usage.Peak_Memory_Bytes.is_none()
		{
			use std::os::windows::io::AsRawHandle;

			Child_Usage = Windows_Read_Handle(
				Process.as_raw_handle() as *mut std::ffi::c_void
			);
		}

		drop(Lease);

		Ok((Status, Child_Usage))
	}

	#[cfg(all(unix, not(target_family = "wasm")))]
	{
		let Before = Read_Children();

		let Status = Process.wait()?;

		let After = Read_Children();

		Ok((Status, Subtract(Before, After)))
	}

	#[cfg(not(any(windows, all(unix, not(target_family = "wasm")))))]
	{
		let Status = Process.wait()?;

		Ok((Status, Usage::default()))
	}
}

#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Job_Basic_Accounting_Information {
	TotalUserTime: i64,

	TotalKernelTime: i64,

	ThisPeriodTotalUserTime: i64,

	ThisPeriodTotalKernelTime: i64,

	TotalPageFaultCount: u32,

	TotalProcesses: u32,

	ActiveProcesses: u32,

	TotalTerminatedProcesses: u32,
}

#[cfg(windows)]
const JOB_OBJECT_BASIC_ACCOUNTING_INFORMATION_CLASS: u32 = 1;

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {

	fn QueryInformationJobObject(
		hJob: *mut std::ffi::c_void,

		JobObjectInformationClass: u32,

		lpJobObjectInformation: *mut std::ffi::c_void,

		cbJobObjectInformationLength: u32,

		lpReturnLength: *mut u32,
	) -> i32;
}

#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Process_Memory_Counter {
	cb: u32,

	Page_Fault_Count: u32,

	Peak_Working_Set_Size: usize,

	Working_Set_Size: usize,

	Quota_Peak_Paged_Pool_Usage: usize,

	Quota_Paged_Pool_Usage: usize,

	Quota_Peak_Non_Paged_Pool_Usage: usize,

	Quota_Non_Paged_Pool_Usage: usize,

	Pagefile_Usage: usize,

	Peak_Pagefile_Usage: usize,
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {

	fn K32GetProcessMemoryInfo(
		Process: *mut std::ffi::c_void,

		Counters: *mut Process_Memory_Counter,

		cb: u32,
	) -> i32;
}

#[cfg(windows)]
fn Windows_Read() -> Usage {
	// SAFETY: GetCurrentProcess returns a valid pseudo handle for this process.
	let Current =
		unsafe { super::Native::Windows::Kernel32::GetCurrentProcess() };

	Windows_Read_Handle(Current)
}

#[cfg(windows)]
fn Windows_Read_Handle(Handle: *mut std::ffi::c_void) -> Usage {
	let mut Creation =
		super::Native::Windows::Types::File_Time::Struct::default();

	let mut Exit = super::Native::Windows::Types::File_Time::Struct::default();

	let mut Kernel =
		super::Native::Windows::Types::File_Time::Struct::default();

	let mut User = super::Native::Windows::Types::File_Time::Struct::default();

	// SAFETY: the handle is valid and every out pointer references a live
	// FILETIME value.
	let Times = unsafe {
		super::Native::Windows::Kernel32::GetProcessTimes(
			Handle,
			&mut Creation,
			&mut Exit,
			&mut Kernel,
			&mut User,
		)
	};

	let CPU_Millis = (Times != 0).then(|| {
		let Kernel_Ticks = ((Kernel.dwHighDateTime as u64) << 32)
			| Kernel.dwLowDateTime as u64;

		let User_Ticks =
			((User.dwHighDateTime as u64) << 32) | User.dwLowDateTime as u64;

		// FILETIME is 100 ns ticks: 10_000 ticks per millisecond.
		(Kernel_Ticks + User_Ticks) / 10_000
	});

	let mut Counters = Process_Memory_Counter::default();

	Counters.cb = std::mem::size_of::<Process_Memory_Counter>() as u32;

	// SAFETY: the handle is valid and Counters is a live writable
	// PROCESS_MEMORY_COUNTERS-sized buffer.
	let Memory =
		unsafe { K32GetProcessMemoryInfo(Handle, &mut Counters, Counters.cb) };

	let Peak_Memory_Bytes =
		(Memory != 0).then_some(Counters.Peak_Working_Set_Size as u64);

	Usage { CPU_Millis, Peak_Memory_Bytes }
}

#[cfg(all(unix, not(target_family = "wasm")))]
fn Unix_Read() -> Usage { Unix_Read_Which(libc::RUSAGE_SELF) }

#[cfg(all(unix, not(target_family = "wasm")))]
fn Unix_Read_Which(Who: libc::c_int) -> Usage {
	// SAFETY: a zeroed rusage is a valid output buffer for getrusage.
	let mut Raw = unsafe { std::mem::zeroed::<libc::rusage>() };

	// SAFETY: `Who` is a valid RUSAGE_* selector with a live writable rusage
	// buffer.
	let Read = unsafe { libc::getrusage(Who, &mut Raw) };

	if Read != 0 {
		return Usage::default();
	}

	let User_Millis = (Raw.ru_utime.tv_sec as u64)
		.saturating_mul(1_000)
		.saturating_add(Raw.ru_utime.tv_usec as u64 / 1_000);

	let Kernel_Millis = (Raw.ru_stime.tv_sec as u64)
		.saturating_mul(1_000)
		.saturating_add(Raw.ru_stime.tv_usec as u64 / 1_000);

	let Raw_Peak = Raw.ru_maxrss as u64;

	let Peak_Memory_Bytes = match cfg!(target_os = "macos") {
		true => Raw_Peak,

		false => Raw_Peak.saturating_mul(1024),
	};

	Usage {
		CPU_Millis: Some(User_Millis.saturating_add(Kernel_Millis)),

		Peak_Memory_Bytes: Some(Peak_Memory_Bytes),
	}
}

#[cfg(test)]
mod Test {
	use super::{Read, Subtract, Usage};

	#[test]
	fn Subtract_CPU_Delta_And_Keep_High_Water_Peak() {
		let Before =
			Usage { CPU_Millis: Some(10), Peak_Memory_Bytes: Some(100) };

		let After =
			Usage { CPU_Millis: Some(17), Peak_Memory_Bytes: Some(140) };

		let Delta = Subtract(Before, After);

		assert_eq!(Delta.CPU_Millis, Some(7));

		assert_eq!(Delta.Peak_Memory_Bytes, Some(140));

		assert!(
			Delta
				.CPU_Millis
				.is_some_and(|Value| Value <= After.CPU_Millis.unwrap_or(0))
		);

		let Unknown = Subtract(Usage::default(), Usage::default());

		assert_eq!(Unknown, Usage::default());

		assert!(
			Read().CPU_Millis.is_some()
				|| !cfg!(any(windows, all(unix, not(target_family = "wasm"))))
		);
	}
}
