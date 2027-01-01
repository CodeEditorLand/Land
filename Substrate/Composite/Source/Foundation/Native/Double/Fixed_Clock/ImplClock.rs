//! # Composite::Foundation::Native::Double::Fixed_Clock::ImplClock: Clock for Fixed_Clock

impl Clock for Fixed_Clock {

	fn Now(&self) -> u64 { self.0 }
}

use super::DoubleFixed_Clock as Fixed_Clock;

use crate::Foundation::Native::Contract::Clock::ContractClock as Clock;
