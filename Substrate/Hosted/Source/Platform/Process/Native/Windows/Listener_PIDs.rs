//! # Hosted::Platform::Process::Native::Windows::Listener_PIDs: resolve listening PIDs for a port from the Windows TCP owner tables

/// Resolves listening PIDs for `Port` from the Windows TCP owner tables.
#[cfg(windows)]
pub(in crate::Platform::Process) fn Fn(Port: u16) -> Vec<u32> {
	let mut Rows = Vec::new();

	Rows.extend(super::TCP_Rows::Fn(AF_INET));

	Rows.extend(super::TCP_Rows::Fn(AF_INET6));

	crate::Platform::Process::Sweep::Select_Listener_PIDs::Fn(&Rows, Port)
}

use super::Constants::{
	AF_INET::Const as AF_INET,
	AF_INET6::Const as AF_INET6,
};
