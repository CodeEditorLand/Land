//! # Composite::Foundation::Native::Double::Empty_Environment::ImplEnvironment: Environment for Empty_Environment

impl Environment for Empty_Environment {

	fn Get(&self, _Key:&str) -> Option<String> { None }
}

use super::DoubleEmpty_Environment as Empty_Environment;

use crate::Foundation::Native::Contract::Environment::ContractEnvironment as Environment;
