//! # Constructive::Registry::Contract::Registry_Spec: one settled registry specification

/// One settled registry: file name, expanded renderer, template renderer.
pub type Type = (&'static str, Registry_Render, Registry_Render);

use super::Registry_Render::Type as Registry_Render;
