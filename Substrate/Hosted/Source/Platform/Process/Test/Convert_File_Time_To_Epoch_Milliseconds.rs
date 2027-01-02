//! # Hosted::Platform::Process::Test::Convert_File_Time_To_Epoch_Milliseconds: convert file time to epoch milliseconds

#[test]
fn Fn() {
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

use crate::Platform::Process::Native::File_Time_To_Unix_Millis::Fn as File_Time_To_Unix_Millis;
use crate::Platform::Process::Native::Windows_Epoch_Difference::Const as WINDOWS_EPOCH_DIFFERENCE;
