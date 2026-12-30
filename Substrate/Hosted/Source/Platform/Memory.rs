//! # Hosted::Platform::Memory: host available physical memory
//!
//! ## Contract
//!
//! - `Available_Bytes() -> Option<u64>`: physical memory currently available to
//!   new allocations, in bytes, when the platform exposes it; `None` when the
//!   platform cannot answer or the reading is not positive.
//! - Windows reads `GlobalMemoryStatusEx().ullAvailPhys`; Unix reads
//!   `sysconf(_SC_AVPHYS_PAGES)` times `sysconf(_SC_PAGESIZE)`; other targets
//!   return `None`.
//!
//! ## Limits
//!
//! - One advisory snapshot, not a reservation and not a cgroup-aware limit.
//! - A failed or zero OS reading is `None`, never a guessed value.
//! - The caller decides how much of the snapshot a pool may draw on;
//!   `Hosted::Execution::Worker` owns that headroom policy.

/// Physical memory currently available to new allocations, in bytes.
pub fn Available_Bytes() -> Option<u64> {

	#[cfg(windows)]
	{
		Windows_Available_Bytes()
	}

	#[cfg(all(unix, not(target_family = "wasm")))]
	{
		Unix_Available_Bytes()
	}

	#[cfg(not(any(windows, all(unix, not(target_family = "wasm")))))]
	{
		None
	}
}

#[cfg(windows)]
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Memory_Status {

	Length:u32,

	Memory_Load:u32,

	Total_Physical:u64,

	Available_Physical:u64,

	Total_Page_File:u64,

	Available_Page_File:u64,

	Total_Virtual:u64,

	Available_Virtual:u64,

	Available_Extended_Virtual:u64,
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {

	fn GlobalMemoryStatusEx(Buffer:*mut Memory_Status) -> i32;
}

#[cfg(windows)]
fn Windows_Available_Bytes() -> Option<u64> {

	let mut Status = Memory_Status::default();

	Status.Length = std::mem::size_of::<Memory_Status>() as u32;

	// SAFETY: Status is a live writable MEMORYSTATUSEX-sized buffer whose
	// Length field names its size.
	let Succeeded = unsafe { GlobalMemoryStatusEx(&mut Status) };

	(Succeeded != 0 && Status.Available_Physical > 0)
		.then_some(Status.Available_Physical)
}

#[cfg(all(unix, not(target_family = "wasm")))]
fn Unix_Available_Bytes() -> Option<u64> {

	// SAFETY: sysconf is a pure query for a valid name constant.
	let Pages = unsafe { libc::sysconf(libc::_SC_AVPHYS_PAGES) };

	// SAFETY: sysconf is a pure query for a valid name constant.
	let Page_Size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };

	(Pages > 0 && Page_Size > 0)
		.then(|| (Pages as u64).saturating_mul(Page_Size as u64))
}

#[cfg(test)]
mod Test {
	use super::Available_Bytes;

	#[test]
	fn Available_Memory_Is_A_Positive_Snapshot_Or_Unknown() {
		match Available_Bytes() {
			Some(Bytes) => assert!(Bytes > 0),

			None => {},
		}
	}
}
