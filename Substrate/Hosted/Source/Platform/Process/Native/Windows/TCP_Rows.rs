//! # Hosted::Platform::Process::Native::Windows::TCP_Rows: read one IPv4 or IPv6 TCP_TABLE_OWNER_PID_LISTENER table

/// Reads one IPv4 or IPv6 `TCP_TABLE_OWNER_PID_LISTENER` table.
#[cfg(windows)]
pub(super) fn Fn(Family: u32) -> Vec<(u16, u32, u32)> {
	let mut Size = 0u32;

	// SAFETY: a null table with zero size asks for the required buffer size.
	let First = unsafe {
		GetExtendedTcpTable(
			std::ptr::null_mut(),
			&mut Size,
			0,
			Family,
			TCP_TABLE_OWNER_PID_LISTENER,
			0,
		)
	};

	if First != ERROR_INSUFFICIENT_BUFFER && First != 0 {
		return Vec::new();
	}

	if Size == 0 {
		Size = 64 * 1024;
	}

	// Word-sized allocation keeps the table aligned for the u32 header/rows.
	let Words = ((Size as usize).div_ceil(4)).max(16) + 64;

	let mut Buffer = vec![0u32; Words];

	let mut Length = (Buffer.len() * 4) as u32;

	// SAFETY: Buffer is writable for Length bytes.
	let Status = unsafe {
		GetExtendedTcpTable(
			Buffer.as_mut_ptr().cast(),
			&mut Length,
			0,
			Family,
			TCP_TABLE_OWNER_PID_LISTENER,
			0,
		)
	};

	if Status != 0 || Length < 4 {
		return Vec::new();
	}

	let Base = Buffer.as_ptr() as *const u8;

	// SAFETY: the table header is one u32 and Length >= 4.
	let Count =
		unsafe { std::ptr::read_unaligned(Base.cast::<u32>()) } as usize;

	let (Row_Size, Port_Offset, State_Offset, PID_Offset) = if Family == AF_INET
	{
		(24usize, 8usize, 0usize, 20usize)
	} else {
		(56usize, 20usize, 48usize, 52usize)
	};

	let Available = (Length as usize).saturating_sub(4) / Row_Size;

	let mut Rows = Vec::with_capacity(Count.min(Available));

	for Index in 0..Count.min(Available) {
		let Offset = 4 + Index * Row_Size;

		// SAFETY: the offset lies inside the returned table for every row.
		let Local_Port = unsafe {
			std::ptr::read_unaligned(
				Base.add(Offset + Port_Offset).cast::<u32>(),
			)
		};

		// SAFETY: same row bounds as above.
		let State = unsafe {
			std::ptr::read_unaligned(
				Base.add(Offset + State_Offset).cast::<u32>(),
			)
		};

		// SAFETY: same row bounds as above.
		let PID = unsafe {
			std::ptr::read_unaligned(
				Base.add(Offset + PID_Offset).cast::<u32>(),
			)
		};

		Rows.push((Port_From_Network_Order(Local_Port), State, PID));
	}

	Rows
}

use super::{
	Constants::{
		AF_INET::Const as AF_INET,
		ERROR_INSUFFICIENT_BUFFER::Const as ERROR_INSUFFICIENT_BUFFER,
		TCP_TABLE_OWNER_PID_LISTENER::Const as TCP_TABLE_OWNER_PID_LISTENER,
	},
	Iphlpapi::GetExtendedTcpTable,
};
use crate::Platform::Process::Sweep::Port_From_Network_Order::Fn as Port_From_Network_Order;
