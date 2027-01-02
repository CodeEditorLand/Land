//! # Hosted::Test::Behavior::Time::Epoch_Conversions_Saturate_Before_The_Epoch: epoch conversions saturate before the epoch

#[test]
fn Fn() {
	let At = UNIX_EPOCH + Duration::from_millis(1234);

	assert_eq!(Unix_Millis(At), 1234);

	assert_eq!(Unix_Nanos(At), 1_234_000_000);

	let Before = UNIX_EPOCH - Duration::from_secs(1);

	assert_eq!(Unix_Millis(Before), 0);

	assert_eq!(Unix_Nanos(Before), 0);

	assert!(Now_Seconds() > 0);

	assert!(Now_Millis() > 0);

	assert!(Now_Micros() > 0);

	assert!(Now_Nanos() > 0);
}

use std::time::{Duration, UNIX_EPOCH};

use Hosted::Time::{
	Now_Micros::Fn as Now_Micros,
	Now_Millis::Fn as Now_Millis,
	Now_Nanos::Fn as Now_Nanos,
	Now_Seconds::Fn as Now_Seconds,
	Unix_Millis::Fn as Unix_Millis,
	Unix_Nanos::Fn as Unix_Nanos,
};
