//! # Constructive::Registry::Macro::Table: declare one settled table

/// Declare every settled table once: its store-reading writer
/// (`Emit_<Family>_Registry`), its expanded and template renderers
/// (`Render_<Family>`, `Template_<Family>`) and its place in the
/// `Registries()` list the settlement loop walks. One line per table replaces
/// three separate lists.
macro_rules! Table {

	(
		$( (
			$Emit:ident,

			$Render:ident,

			$Template:ident,

			$Family:ident $(:: $Family_Sub:ident)*,

			$Expanded:ident,

			$Templated:ident,

			$File:literal
		) ),* $(,)?
	) => {
		$( Emit_Registry!($Emit, $Family $(:: $Family_Sub)*, $Expanded, $File); )*

		$( Render_Registry!($Render, $Template, $Family $(:: $Family_Sub)*, $Expanded, $Templated); )*

		pub fn Registries() -> Vec<$crate::Registry::Contract::Registry_Spec::ContractRegistry_Spec> {
			vec![ $( ( $File, $Render, $Template ) ),* ]
		}
	};
}
