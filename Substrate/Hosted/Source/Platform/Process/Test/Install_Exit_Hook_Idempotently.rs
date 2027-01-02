//! # Hosted::Platform::Process::Test::Install_Exit_Hook_Idempotently: install exit hook idempotently

#[test]
fn Fn() {
	Install_Exit_Hook();

	Install_Exit_Hook();

	Install_Exit_Hook();
}

use crate::Platform::Process::Ownership::Install_Exit_Hook::Fn as Install_Exit_Hook;
