//! # Hosted::Platform::Process::Usage::Test: Usage unit tests

use super::{
	Read::Fn as Read, Struct::Struct as Usage, Subtract::Fn as Subtract,
};

#[test]
fn Subtract_CPU_Delta_And_Keep_High_Water_Peak() {
	let Before = Usage { CPU_Millis: Some(10), Peak_Memory_Bytes: Some(100) };

	let After = Usage { CPU_Millis: Some(17), Peak_Memory_Bytes: Some(140) };

	let Delta = Subtract(Before, After);

	assert_eq!(Delta.CPU_Millis, Some(7));

	assert_eq!(Delta.Peak_Memory_Bytes, Some(140));

	assert!(
		Delta
			.CPU_Millis
			.is_some_and(|Value| Value <= After.CPU_Millis.unwrap_or(0))
	);

	let Unknown = Subtract(Usage::default(), Usage::default());

	assert_eq!(Unknown, Usage::default());

	assert!(
		Read().CPU_Millis.is_some()
			|| !cfg!(any(windows, all(unix, not(target_family = "wasm"))))
	);
}
