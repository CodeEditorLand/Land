//! # Hosted::Platform::Process::Native::Windows::Kernel32: kernel32 foreign declarations for job, process, time and snapshot calls

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {

	pub(in crate::Platform::Process) fn CreateJobObjectW(
		lpJobAttributes: *mut std::ffi::c_void,

		lpName: *const u16,
	) -> *mut std::ffi::c_void;

	pub(in crate::Platform::Process) fn SetInformationJobObject(
		hJob: *mut std::ffi::c_void,

		JobObjectInformationClass: u32,

		lpJobObjectInformation: *const std::ffi::c_void,

		cbJobObjectInformationLength: u32,
	) -> i32;

	pub(in crate::Platform::Process) fn AssignProcessToJobObject(
		hJob: *mut std::ffi::c_void,

		hProcess: *mut std::ffi::c_void,
	) -> i32;

	pub(in crate::Platform::Process) fn TerminateJobObject(
		hJob: *mut std::ffi::c_void,
		uExitCode: u32,
	) -> i32;

	pub(in crate::Platform::Process) fn CloseHandle(
		hObject: *mut std::ffi::c_void,
	) -> i32;

	pub(in crate::Platform::Process) fn GetLastError() -> u32;

	pub(in crate::Platform::Process) fn OpenProcess(
		dwDesiredAccess: u32,

		bInheritHandle: i32,

		dwProcessId: u32,
	) -> *mut std::ffi::c_void;

	pub(in crate::Platform::Process) fn TerminateProcess(
		hProcess: *mut std::ffi::c_void,
		uExitCode: u32,
	) -> i32;

	pub(in crate::Platform::Process) fn WaitForSingleObject(
		hHandle: *mut std::ffi::c_void,

		dwMilliseconds: u32,
	) -> u32;

	pub(in crate::Platform::Process) fn GetProcessTimes(
		hProcess: *mut std::ffi::c_void,

		lpCreationTime: *mut super::Types::File_Time::Struct,

		lpExitTime: *mut super::Types::File_Time::Struct,

		lpKernelTime: *mut super::Types::File_Time::Struct,

		lpUserTime: *mut super::Types::File_Time::Struct,
	) -> i32;

	pub(in crate::Platform::Process) fn QueryFullProcessImageNameW(
		hProcess: *mut std::ffi::c_void,

		dwFlags: u32,

		lpExeName: *mut u16,

		lpdwSize: *mut u32,
	) -> i32;

	pub(in crate::Platform::Process) fn CreateToolhelp32Snapshot(
		dwFlags: u32,

		th32ProcessID: u32,
	) -> *mut std::ffi::c_void;

	pub(in crate::Platform::Process) fn Process32FirstW(
		hSnapshot: *mut std::ffi::c_void,

		lppe: *mut super::Types::Process_Entry::Struct,
	) -> i32;

	pub(in crate::Platform::Process) fn Process32NextW(
		hSnapshot: *mut std::ffi::c_void,

		lppe: *mut super::Types::Process_Entry::Struct,
	) -> i32;

	pub(in crate::Platform::Process) fn GetCurrentProcess()
	-> *mut std::ffi::c_void;
}
