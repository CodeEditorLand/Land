//! # Hosted::Platform::Process::Native::Windows::Ntdll: ntdll command-line foreign declaration

#[cfg(windows)]
#[link(name = "ntdll")]
unsafe extern "system" {

	pub(in crate::Platform::Process) fn NtQueryInformationProcess(
		ProcessHandle: *mut std::ffi::c_void,

		ProcessInformationClass: u32,

		ProcessInformation: *mut std::ffi::c_void,

		ProcessInformationLength: u32,

		ReturnLength: *mut u32,
	) -> i32;
}
