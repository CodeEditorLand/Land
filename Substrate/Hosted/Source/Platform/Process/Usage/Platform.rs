//! # Hosted::Platform::Process::Usage::Platform: private per-OS usage probes
//!
//! ## Contract
//!
//! - Windows: `GetProcessTimes` + `K32GetProcessMemoryInfo` for own/child handles,
//!   Windows job-object accounting for `Read_Job::Fn`, and the temporary-lease wait
//!   probe for `Wait_Child::Fn`.
//! - Unix: `getrusage(RUSAGE_SELF|RUSAGE_CHILDREN)` with macOS bytes vs KiB
//!   `ru_maxrss` scaling.
//!
//! ## Limits
//!
//! - Private support for the public Usage leaves; no public exports here.

#[cfg(windows)]
pub(super) fn Windows_Read() -> super::Struct::Struct {
	// SAFETY: GetCurrentProcess returns a valid pseudo handle for this process.
	let Current =
		unsafe { super::super::Native::Windows::Kernel32::GetCurrentProcess() };

	Windows_Read_Handle(Current)
}

#[cfg(windows)]
pub(super) fn Windows_Read_Handle(
	Handle: *mut std::ffi::c_void,
) -> super::Struct::Struct {
	let mut Creation =
		super::super::Native::Windows::Types::File_Time::Struct::default();

	let mut Exit = super::super::Native::Windows::Types::File_Time::Struct::default();

	let mut Kernel =
		super::super::Native::Windows::Types::File_Time::Struct::default();

	let mut User = super::super::Native::Windows::Types::File_Time::Struct::default();

	// SAFETY: the handle is valid and every out pointer references a live
	// FILETIME value.
	let Times = unsafe {
		super::super::Native::Windows::Kernel32::GetProcessTimes(
			Handle,
			&mut Creation,
			&mut Exit,
			&mut Kernel,
			&mut User,
		)
	};

	let CPU_Millis = (Times != 0).then(|| {
		let Kernel_Ticks =
			((Kernel.dwHighDateTime as u64) << 32) | Kernel.dwLowDateTime as u64;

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

	super::Struct::Struct { CPU_Millis, Peak_Memory_Bytes }
}

#[cfg(windows)]
pub(super) fn Windows_Read_Job(Job: usize) -> super::Struct::Struct {
	if Job == 0 {
		return super::Struct::Struct::default();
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
		super::super::Native::Windows::Types::Job_Extended_Limit_Information::Struct::default();

	// SAFETY: `Handle` is an open job handle and `Extended` is a live
	// writable JOBOBJECT_EXTENDED_LIMIT_INFORMATION.
	let Extended_Read = unsafe {
		QueryInformationJobObject(
			Handle,

			super::super::Native::Windows::Constants::JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS::Const,

			(&mut Extended as *mut super::super::Native::Windows::Types::Job_Extended_Limit_Information::Struct)
				.cast(),

			std::mem::size_of::<super::super::Native::Windows::Types::Job_Extended_Limit_Information::Struct>() as u32,

			&mut Returned,
		)
	};

	let Peak_Memory_Bytes =
		(Extended_Read != 0).then_some(Extended.PeakJobMemoryUsed as u64);

	super::Struct::Struct { CPU_Millis, Peak_Memory_Bytes }
}

#[cfg(windows)]
pub(super) fn Windows_Wait_Child(
	Process: &mut std::process::Child,
) -> std::io::Result<(std::process::ExitStatus, super::Struct::Struct)> {
	let Lease = super::super::Ownership::Lease::Struct::Attach(
		Process.id(),
		super::super::Ownership::Policy::Enum::Owned,
		std::time::Duration::from_millis(500),
	)
	.ok();

	let Status = Process.wait()?;

	let mut Child_Usage = match &Lease {
		Some(Lease) => Lease.Usage(),

		None => super::Struct::Struct::default(),
	};

	if Child_Usage.CPU_Millis.is_none() && Child_Usage.Peak_Memory_Bytes.is_none() {
		use std::os::windows::io::AsRawHandle;

		Child_Usage = Windows_Read_Handle(
			Process.as_raw_handle() as *mut std::ffi::c_void
		);
	}

	drop(Lease);

	Ok((Status, Child_Usage))
}

#[cfg(all(unix, not(target_family = "wasm")))]
pub(super) fn Unix_Read() -> super::Struct::Struct { Unix_Read_Which(libc::RUSAGE_SELF) }

#[cfg(all(unix, not(target_family = "wasm")))]
pub(super) fn Unix_Read_Which(Who: libc::c_int) -> super::Struct::Struct {
	// SAFETY: a zeroed rusage is a valid output buffer for getrusage.
	let mut Raw = unsafe { std::mem::zeroed::<libc::rusage>() };

	// SAFETY: `Who` is a valid RUSAGE_* selector with a live writable rusage
	// buffer.
	let Read = unsafe { libc::getrusage(Who, &mut Raw) };

	if Read != 0 {
		return super::Struct::Struct::default();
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

	super::Struct::Struct {
		CPU_Millis: Some(User_Millis.saturating_add(Kernel_Millis)),

		Peak_Memory_Bytes: Some(Peak_Memory_Bytes),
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
