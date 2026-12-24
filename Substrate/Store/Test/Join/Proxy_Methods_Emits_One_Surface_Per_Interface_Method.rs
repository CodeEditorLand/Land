//! # LibraryStore::Test::Join::Proxy_Methods_Emits_One_Surface_Per_Interface_Method: Proxy Methods Emits One Surface Per Interface Method
//!
//! ## Contract
//!
//! - `Fn` pins the `Proxy_Methods_Emits_One_Surface_Per_Interface_Method` case as authored.

#[test]
fn Fn() {
	let Proxy = Proxy::Type {
		Derivation:String::from("oxc:proxy"),

		ID:String::from("MainThreadStatusbar"),

		Interface:String::from("IStatusbar"),

		Line:Some(12),

		Module:String::from("src/vs/workbench/api/common/extHostStatusbar.ts"),

		Side:String::from("browser"),

		SourceSha256:None,
	};

	let Schema = Schema::Type {
		Derivation:String::from("oxc:schema"),

		Extends:Vec::new(),

		Holes:Vec::new(),

		ID:String::from(
			"src/vs/workbench/services/statusbar/common/statusbar.ts#\
			 IStatusbar",
		),

		Kind:String::from("interface"),

		Line:Some(4),

		Members:vec![
			Schema::Member {
				Name:String::from("setEntry"),

				Kind:String::from("method"),

				Signature:String::from(
					"setEntry(entry: IStatusbarEntry): void",
				),
			},
			Schema::Member {
				Name:String::from("isVisible"),

				Kind:String::from("property"),

				Signature:String::from("isVisible: boolean"),
			},
		],

		Module:String::from(
			"src/vs/workbench/services/statusbar/common/statusbar.ts",
		),

		Name:String::from("IStatusbar"),

		Side:String::from("browser"),

		SourceSha256:None,
	};

	let Rows = LibraryStore::Inventory::Join::Proxy_Methods::Fn(&[Proxy], &[Schema]);

	assert_eq!(
		Rows.len(),
		1,
		"only method members become surfaces: {:?}",
		Rows.iter().map(|Each| &Each.ID).collect::<Vec<_>>()
	);

	assert_eq!(Rows[0].ID, "Proxy/proxy-method/MainThreadStatusbar/setEntry");

	assert_eq!(Rows[0].Method, "setEntry");

	assert_eq!(Rows[0].Provider, "Unknown");

	assert_eq!(Rows[0].Plane, "Proxy");

	assert!(
		LibraryStore::Inventory::Mechanism::Planes::Const.contains(&Rows[0].Plane.as_str()),
		"Proxy plane must be in Mechanism::Planes"
	);

	assert!(
		LibraryStore::Inventory::Mechanism::Defaults().iter().any(|Each| {
			Each.ID == Rows[0].Mechanism && Each.Plane == Rows[0].Plane
		}),
		"proxy-method must be a declared Mechanism row"
	);
}

use std::path::Path;
use LibraryStore::Contract::Command;
use LibraryStore::Contract::Proxy;
use LibraryStore::Contract::Route;
use LibraryStore::Contract::Schema;
use LibraryStore::Contract::Service;
