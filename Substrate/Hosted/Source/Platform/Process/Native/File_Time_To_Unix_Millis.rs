//! # Hosted::Platform::Process::Native::File_Time_To_Unix_Millis: convert a Windows FILETIME 100-nanosecond count to epoch milliseconds

/// Converts a Windows `FILETIME` 100-nanosecond count to epoch milliseconds.
pub fn Fn(Raw: u64) -> Option<u64> {
	if Raw == 0 {
		return None;
	}

	Some(Raw.saturating_sub(super::Windows_Epoch_Difference::Const) / 10_000)
}
