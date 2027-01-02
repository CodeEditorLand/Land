//! # Hosted::Platform::Process::Native::Windows::Iphlpapi: iphlpapi TCP owner-table foreign declaration

#[cfg(windows)]
#[link(name = "iphlpapi")]
unsafe extern "system" {

	pub(in crate::Platform::Process) fn GetExtendedTcpTable(
		pTcpTable: *mut std::ffi::c_void,

		pdwSize: *mut u32,

		bOrder: i32,

		ulAf: u32,

		TableClass: u32,

		Reserved: u32,
	) -> u32;
}
