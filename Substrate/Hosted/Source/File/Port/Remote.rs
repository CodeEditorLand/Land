//! # Hosted::File::Port::Remote: the transport-backed adapter
//!
//! ## Contract
//!
//! - `Transport::Trait` is the one synchronous transport seam:
//!   `Execute(Request) -> Result<Response, Error>`.
//! - `Struct::New(Arc<dyn Transport::Trait>)` and
//!   `Struct::From_Function(closure)` build a remote adapter that implements
//!   `Provider::Trait` by delegating every typed request to the transport.
//! - `MUST` keep typed errors intact; a transport returns the same
//!   `Error::Enum` taxonomy as local and virtual adapters.
//!
//! ## Limits
//!
//! - Synchronous only; asynchronous bridges use `Port::Async::Remote` with an
//!   `Async::Transport::Trait`.
//! - Does not choose a wire encoding or map method names; the transport owns
//!   the remote protocol.

/// One synchronous remote transport.
pub trait Transport_Trait: Send + Sync {

	/// Executes one typed request against the remote provider.
	fn Execute(
		&self,

		Request:Request::Enum,
	) -> Result<Response::Enum, Error::Enum>;
}

/// The transport-backed remote adapter.
pub struct Struct {

	Transport:Arc<dyn Transport_Trait>,
}

impl Struct {

	/// Builds a remote adapter over one transport.
	pub fn New(Transport:Arc<dyn Transport_Trait>) -> Self {
		Self { Transport }
	}

	/// Builds a remote adapter over one closure.
	pub fn From_Function<Function>(Function:Function) -> Self
	where
		Function: Fn(Request::Enum) -> Result<Response::Enum, Error::Enum>
			+ Send
			+ Sync
			+ 'static, {
		Self::New(Arc::new(Function_Transport { Function }))
	}
}

impl Provider::Trait for Struct {

	fn Execute(
		&self,

		Operation:Request::Enum,
	) -> Result<Response::Enum, Error::Enum> {
		self.Transport.Execute(Operation)
	}
}

struct Function_Transport<Function> {

	Function:Function,
}

impl<Function> Transport_Trait for Function_Transport<Function>
where
	Function:
		Fn(Request::Enum) -> Result<Response::Enum, Error::Enum> + Send + Sync,

{

	fn Execute(
		&self,

		Request:Request::Enum,
	) -> Result<Response::Enum, Error::Enum> {
		(self.Function)(Request)
	}
}

use std::sync::Arc;

use super::{Error, Provider, Request, Response};
