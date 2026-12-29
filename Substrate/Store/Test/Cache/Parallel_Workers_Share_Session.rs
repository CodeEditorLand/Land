//! # LibraryStore::Test::Cache::Parallel_Workers_Share_Session: parallel
//! workers serialize through one held writer handle

use std::path::PathBuf;

use Hosted::FactScan::{Configuration, Record as Envelope};

use crate::Payload;

fn Configuration(Directory:PathBuf) -> Configuration::Struct {
	Configuration::Struct {
		Enabled:true,

		Directory,

		Max_Bytes:0,

		Version:String::from("store-factscan-test/1"),

		Threads:0,
	}
}

#[test]
fn Fn() {
	let Root = TestSupport::Scratch::Dir::Fn("store-factscan", "parallel");

	let Cache = Root.join("cache");

	let Config = Configuration(Cache);

	let Session =
		LibraryStore::Cache::FactScan::Session::Open(&Config).expect("opens");

	let Workers = 8usize;

	let Per_Worker = 16usize;

	std::thread::scope(|Scope| {
		for Worker in 0..Workers {
			let Session = &Session;

			Scope.spawn(move || {
				for Index in 0..Per_Worker {
					let Key = format!("key-{Worker}-{Index}");

					let Record = Envelope::Struct::New(
						&Key,
						"store-factscan-test/1",
						"vs/a.ts",
						"content-sha",
						"kinds-sha",
						"enums-sha",
						Payload::Contribution(vec![Key.clone()]),
					);

					assert_eq!(Session.Write(&Record), Ok(true));
				}
			});
		}
	});

	assert_eq!(Session.Count(), Ok(Workers * Per_Worker));

	for Worker in 0..Workers {
		for Index in 0..Per_Worker {
			let Key = format!("key-{Worker}-{Index}");

			let Loaded =
				Session.Read::<Payload>(&Key).expect("record reads back");

			assert_eq!(
				Loaded.Data,
				Payload::Contribution(vec![Key.clone()])
			);
		}
	}

	drop(Session);

	TestSupport::Scratch::Clean::Fn(&Root);
}
