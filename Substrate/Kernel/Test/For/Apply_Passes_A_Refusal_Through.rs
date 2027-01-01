//! # Kernel::Test::For::Apply_Passes_A_Refusal_Through: refusal passthrough
//!
//! ## Contract
//!
//! - A refusing recursor returns its refusal unchanged through `Apply`.

#[test]
fn Fn() {

	assert_eq!(For::New(Refuse, 3u32).Apply(), Err(String::from("refused 3")));
}

use Kernel::For::KernelFor as For;

use crate::Support::Recursor::Refuse::Struct as Refuse;
