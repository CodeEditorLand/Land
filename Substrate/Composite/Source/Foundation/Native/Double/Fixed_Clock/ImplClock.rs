//! # Composite::Foundation::Native::Double::Fixed_Clock::ImplClock: Clock for Fixed_Clock

impl Clock for Fixed_Clock {

	fn Now(&self) -> u64 { self.0 }
}

use super::Struct as Fixed_Clock;

use crate::Foundation::Native::Contract::Clock::Trait as Clock;
