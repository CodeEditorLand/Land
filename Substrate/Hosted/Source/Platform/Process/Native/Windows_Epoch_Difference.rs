//! # Hosted::Platform::Process::Native::Windows_Epoch_Difference: seconds between the Windows FILETIME epoch and the Unix epoch in 100-nanosecond ticks

/// Seconds between the Windows `FILETIME` epoch (1601-01-01) and the Unix
/// epoch (1970-01-01), in 100-nanosecond ticks.
pub(in crate::Platform::Process) const Const: u64 = 116_444_736_000_000_000;
