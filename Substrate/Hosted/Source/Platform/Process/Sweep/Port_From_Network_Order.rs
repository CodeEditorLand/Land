//! # Hosted::Platform::Process::Sweep::Port_From_Network_Order: decode a Windows MIB_TCPROW_OWNER_PID.dwLocalPort network-order value

/// Decodes a Windows `MIB_TCPROW_OWNER_PID.dwLocalPort` network-order value.
pub fn Fn(Value: u32) -> u16 { u16::from_be(Value as u16) }
