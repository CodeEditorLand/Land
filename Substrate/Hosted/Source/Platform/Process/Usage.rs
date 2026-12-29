//! # Hosted::Platform::Process::Usage: own-process CPU time and peak working set
//!
//! ## Contract
//!
//! - `Read() -> Usage`: returns the calling process's accumulated CPU time
//!   (user plus kernel, whole milliseconds) and peak resident memory (bytes)
//!   when the platform exposes them; unsupported fields are `None`.
//! - `Usage.CPU_Millis` is cumulative since process start, so callers compute a
//!   stage delta by subtracting two snapshots. `Usage.Peak_Memory_Bytes` is the
//!   process high-water mark since process start.
//! - Windows reads `GetProcessTimes` and `K32GetProcessMemoryInfo`; Unix reads
//!   `getrusage(RUSAGE_SELF)` (`ru_maxrss` is bytes on macOS and KiB on the
//!   other Unix targets); every other target returns `None` fields.
//!
//! ## Limits
//!
//! - Own process only: child process CPU and memory are not attributed.
//! - CPU time is cumulative process CPU, not wall time.
//! - Peak memory is the process high-water mark, not an isolated per-stage
//!   allocation peak.

/// Own-process usage snapshot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usage {
	/// Cumulative user plus kernel CPU time in whole milliseconds, when the
	/// platform exposes it.
	pub CPU_Millis:Option<u64>,

	/// Peak resident working set in bytes since process start, when the
	/// platform exposes it.
	pub Peak_Memory_Bytes:Option<u64>,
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

#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Process_Memory_Counter {
	cb:u32,

	Page_Fault_Count:u32,

	Peak_Working_Set_Size:usize,

	Working_Set_Size:usize,

	Quota_Peak_Paged_Pool_Usage:usize,

	Quota_Paged_Pool_Usage:usize,

	Quota_Peak_Non_Paged_Pool_Usage:usize,

	Quota_Non_Paged_Pool_Usage:usize,

	Pagefile_Usage:usize,

	Peak_Pagefile_Usage:usize,
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
	fn K32GetProcessMemoryInfo(
		Process:*mut std::ffi::c_void,

		Counters:*mut Process_Memory_Counter,

		cb:u32,
	) -> i32;
}

#[cfg(windows)]
fn Windows_Read() -> Usage {
	// SAFETY: GetCurrentProcess returns a valid pseudo handle for this process.
	let Current = unsafe { super::GetCurrentProcess() };

	let mut Creation = super::File_Time::default();

	let mut Exit = super::File_Time::default();

	let mut Kernel = super::File_Time::default();

	let mut User = super::File_Time::default();

	// SAFETY: the pseudo handle is valid and every out pointer references a
	// live FILETIME value.
	let Times = unsafe {
		super::GetProcessTimes(
			Current,
			&mut Creation,
			&mut Exit,
			&mut Kernel,
			&mut User,
		)
	};

	let CPU_Millis = (Times != 0).then(|| {
		let Kernel_Ticks = ((Kernel.dwHighDateTime as u64) << 32)
			| Kernel.dwLowDateTime as u64;

		let User_Ticks = ((User.dwHighDateTime as u64) << 32)
			| User.dwLowDateTime as u64;

		// FILETIME is 100 ns ticks: 10_000 ticks per millisecond.
		(Kernel_Ticks + User_Ticks) / 10_000
	});

	let mut Counters = Process_Memory_Counter::default();

	Counters.cb = std::mem::size_of::<Process_Memory_Counter>() as u32;

	// SAFETY: the pseudo handle is valid and Counters is a live writable
	// PROCESS_MEMORY_COUNTERS-sized buffer.
	let Memory = unsafe {
		K32GetProcessMemoryInfo(Current, &mut Counters, Counters.cb)
	};

	let Peak_Memory_Bytes =
		(Memory != 0).then_some(Counters.Peak_Working_Set_Size as u64);

	Usage { CPU_Millis, Peak_Memory_Bytes }
}

#[cfg(all(unix, not(target_family = "wasm")))]
fn Unix_Read() -> Usage {
	// SAFETY: a zeroed rusage is a valid output buffer for getrusage.
	let mut Raw = unsafe { std::mem::zeroed::<libc::rusage>() };

	// SAFETY: RUSAGE_SELF with a live writable rusage buffer is valid.
	let Read = unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut Raw) };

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
		CPU_Millis:Some(User_Millis.saturating_add(Kernel_Millis)),

		Peak_Memory_Bytes:Some(Peak_Memory_Bytes),
	}
}
