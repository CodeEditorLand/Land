//! # Spatial::Reflow::Row: one reflowable row
//!
//! ## Contract
//!
//! - `ReflowRowTrait` MUST supply id, path, region, region setter and reseal.
//!
//! ## Limits
//!
//! - Trait contract only; concrete S2 row families live in `Store`.

/// One reflowable row: its path drives its region, and resealing recomputes its
/// digest.
pub trait ReflowRowTrait {

	fn ID(&self) -> &str;

	fn Path(&self) -> &str;

	fn Region(&self) -> &str;

	fn Set_Region(&mut self, Region:String);

	fn Reseal(&mut self);
}
