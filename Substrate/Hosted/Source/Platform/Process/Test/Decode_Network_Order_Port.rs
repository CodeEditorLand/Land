//! # Hosted::Platform::Process::Test::Decode_Network_Order_Port: decode network-order port

#[test]
fn Fn() {
	// 50052 == 0xC384; its network-order bytes read as a little-endian u32
	// are 0x000084C3.
	assert_eq!(Port_From_Network_Order(0x0000_84C3), 50_052);

	assert_eq!(Port_From_Network_Order(0x0000_5000), 80);

	assert_eq!(Port_From_Network_Order(0xFFFF_0100), 1);
}

use crate::Platform::Process::Sweep::Port_From_Network_Order::Fn as Port_From_Network_Order;
