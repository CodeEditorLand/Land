//! # Constructive::Registry::Contract::Registry_Spec: one settled registry specification

/// One settled registry: file name, expanded renderer, template renderer.
pub type ContractRegistry_Spec =
	(&'static str, Registry_Render, Registry_Render);

use super::Registry_Render::ContractRegistry_Render as Registry_Render;
