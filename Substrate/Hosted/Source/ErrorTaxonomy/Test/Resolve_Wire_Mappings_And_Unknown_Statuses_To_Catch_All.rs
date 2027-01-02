//! # Hosted::ErrorTaxonomy::Test::Resolve_Wire_Mappings_And_Unknown_Statuses_To_Catch_All: resolve wire mappings and unknown statuses to catch all

#[test]
fn Fn() {
	let mut Tauri_Codes = BBTreeSet::new();

	for Each in Table::Const {
		assert!(Find::Fn(gRPC_Fallback::Fn(Each.gRPC)).is_some(), "{}", Each.Code);

		assert_eq!(
			From_gRPC::Fn(Each.gRPC).Code,
			Classify::Fn(gRPC_Fallback::Fn(Each.gRPC)).Code,
			"{}",
			Each.Code
		);

		assert!(
			Tauri_Codes.insert(Each.Tauri),
			"duplicate Tauri code {}",
			Each.Tauri
		);

		assert_eq!(
			From_Tauri::Fn(Each.Tauri).Tauri,
			Each.Tauri,
			"{}",
			Each.Code
		);

		assert_eq!(From_RPC::Fn(Each.RPC).RPC, Each.RPC, "{}", Each.Code);

		assert!((100..=599).contains(&Each.HTTP), "{}", Each.Code);

		assert!(Each.gRPC <= 16, "{}", Each.Code);
	}

	assert_eq!(From_gRPC::Fn(99).Code, UnknownCode::Const);

	assert_eq!(From_HTTP::Fn(599).Code, UnknownCode::Const);

	assert_eq!(From_Tauri::Fn("NO_SUCH_TAURI_CODE").Code, UnknownCode::Const);

	assert_eq!(From_RPC::Fn("NO_SUCH_RPC_CODE").Code, UnknownCode::Const);

	assert_eq!(From_gRPC::Fn(5).Code, "common.filesystem.not-found");

	assert_eq!(From_HTTP::Fn(404).Code, "common.filesystem.not-found");

	assert_eq!(From_HTTP::Fn(504).Code, "common.transport.timeout");
}

use bbtree::unsync::BBTreeSet;

use super::super::Entry::Table;
use super::super::Lookup::Classify;
use super::super::Lookup::Find;
use super::super::Lookup::UnknownCode;
use super::super::Wire::From_HTTP;
use super::super::Wire::From_RPC;
use super::super::Wire::From_Tauri;
use super::super::Wire::From_gRPC;
use super::super::Wire::gRPC_Fallback;
