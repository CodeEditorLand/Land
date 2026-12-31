//! # Constructive::Registry::Macro::Table_Expanded: declare one expanded-only table

/// Declare every expanded-only table once (a table with no template form):
/// its writer (`Emit_<Family>_Registry`) and a renderer list
/// `Expanded_Registries()` that `Settle_Expanded` writes in one pass. One line
/// per table replaces one build-script step per table.
macro_rules! Table_Expanded {

	( $( ( $Emit:ident, $Family:ident $(:: $Family_Sub:ident)*, $Render:ident $(:: $Render_Sub:ident)*, $File:literal ) ),* $(,)? ) => {
		$( Emit_Registry!($Emit, $Family $(:: $Family_Sub)*, $Render $(:: $Render_Sub)*, $File); )*

		pub fn Expanded_Registries() -> Vec<(&'static str, $crate::Registry::Contract::Registry_Render::ContractRegistry_Render)> {
			vec![ $( (
				$File,

				|Knowledge:&std::path::Path| -> Result<String, String> {
					let Rows = if Knowledge.is_file() {
						Store::$Family $(:: $Family_Sub)*::Read(Knowledge)?
					} else {
						Vec::new()
					};

					Store::Build::Emit::$Render $(:: $Render_Sub)*(&Rows)
				}
			) ),* ]
		}
	};
}
