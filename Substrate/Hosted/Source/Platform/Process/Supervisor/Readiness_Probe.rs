//! # Hosted::Platform::Process::Supervisor::Readiness_Probe::Readiness_Probe: declarative readiness probes
//!
//! ## Contract
//!
//! - `Readiness_Probe::Immediate`: the child is `Ready` as soon as it is
//!   spawned (the historical sidecar behaviour: connect retries stay with the
//!   caller's client).
//! - `Readiness_Probe::TCP { Host, Port, Interval, Timeout, Request_Timeout }`:
//!   polls a TCP connect every `Interval` until the total `Timeout`; each
//!   attempt is bounded by `Request_Timeout`.
//! - `Readiness_Probe::HTTP { URL, Interval, Timeout, Request_Timeout }`: polls
//!   an HTTP/1.1 `GET` of `URL` (plain `http://host[:port][/path]`) and accepts
//!   a 2xx or 3xx status line, matching the vanilla server health contract.
//!   `Probe_HTTP(URL, Request_Timeout)` is the single HTTP probe exchange
//!   shared with Mountain's `WaitHealthy` helper.
//! - `Check(&self) -> Result<(), String>` performs one attempt; an error text
//!   is the last observed failure (`status <code>`, a connect error, `request
//!   timeout`, `no HTTP status line`).
//! - `Readiness_Failure { Timeout, Last_Error }`: why a child never became
//!   ready; callers format their own timeout message from the configured
//!   `Timeout` and `Last_Error`.
//! - `Parse_Status_Code` and `Parse_HTTP_URL` are pure helpers.
//!
//! ## Limits
//!
//! - HTTP probe is a minimal loopback/health exchange: one request, no redirect
//!   following beyond accepting a 3xx status line, no TLS, no proxy, response
//!   body read only until the header terminator or 16 KiB.
//! - IPv6 authorities use `[address]:port`; other schemes are refused.

/// How the supervisor decides that a spawned child is ready.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Readiness_Probe {
	/// Ready immediately after spawn.
	Immediate,

	/// Ready once a TCP connection to `Host:Port` succeeds.
	TCP {
		/// Host name or address.
		Host: String,

		/// TCP port.
		Port: u16,

		/// Delay between attempts.
		Interval: Duration,

		/// Total readiness budget.
		Timeout: Duration,

		/// Bound for one connect attempt.
		Request_Timeout: Duration,
	},

	/// Ready once `URL` answers with a 2xx or 3xx status line.
	HTTP {
		/// Plain `http://` URL to poll.
		URL: String,

		/// Delay between attempts.
		Interval: Duration,

		/// Total readiness budget.
		Timeout: Duration,

		/// Bound for one request/response exchange.
		Request_Timeout: Duration,
	},
}

impl Readiness_Probe {
	/// Total readiness budget; zero for `Immediate`.
	pub fn Timeout(&self) -> Duration {
		match self {
			Self::Immediate => Duration::ZERO,

			Self::TCP { Timeout, .. } | Self::HTTP { Timeout, .. } => *Timeout,
		}
	}

	/// Delay between attempts; zero for `Immediate`.
	pub fn Interval(&self) -> Duration {
		match self {
			Self::Immediate => Duration::ZERO,

			Self::TCP { Interval, .. } | Self::HTTP { Interval, .. } => {
				*Interval
			},
		}
	}

	/// Performs one readiness attempt.
	pub async fn Check(&self) -> Result<(), String> {
		match self {
			Self::Immediate => Ok(()),

			Self::TCP { Host, Port, Request_Timeout, .. } => {
				let Connect =
					tokio::net::TcpStream::connect((Host.as_str(), *Port));

				match tokio::time::timeout(*Request_Timeout, Connect).await {
					Ok(Ok(_Stream)) => Ok(()),

					Ok(Err(Error)) => Err(Error.to_string()),

					Err(_) => Err(String::from("tcp connect timeout")),
				}
			},

			Self::HTTP { URL, Request_Timeout, .. } => {
				Probe_HTTP(URL, *Request_Timeout).await
			},
		}
	}
}

/// Why a supervised child did not become ready within its budget.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Readiness_Failure {
	/// Configured total readiness budget.
	pub Timeout: Duration,

	/// Last observed probe failure or termination reason.
	pub Last_Error: String,
}

/// Performs one HTTP/1.1 GET exchange against `URL`, bounded by
/// `Request_Timeout`, and accepts a 2xx or 3xx status line.
pub async fn Probe_HTTP(
	URL: &str,

	Request_Timeout: Duration,
) -> Result<(), String> {
	let (Host, Port, Path) = Parse_HTTP_URL(URL)?;

	let Exchange = async {
		let mut Stream = tokio::net::TcpStream::connect((Host.as_str(), Port))
			.await
			.map_err(|Error| Error.to_string())?;

		let Request = format!(
			"GET {Path} HTTP/1.1\r\nHost: {Host}:{Port}\r\nConnection: \
			 close\r\nUser-Agent: HostedProcessSupervisor\r\n\r\n"
		);

		use tokio::io::{AsyncReadExt, AsyncWriteExt};

		Stream
			.write_all(Request.as_bytes())
			.await
			.map_err(|Error| Error.to_string())?;

		Stream.flush().await.map_err(|Error| Error.to_string())?;

		let mut Buffer = Vec::new();

		let mut Chunk = [0u8; 1024];

		loop {
			let Read = Stream
				.read(&mut Chunk)
				.await
				.map_err(|Error| Error.to_string())?;

			if Read == 0 {
				break;
			}

			Buffer.extend_from_slice(&Chunk[..Read]);

			if Buffer.windows(4).any(|Window| Window == b"\r\n\r\n")
				|| Buffer.len() >= 16 * 1024
			{
				break;
			}
		}

		let Text = String::from_utf8_lossy(&Buffer);

		let First = Text.lines().next().unwrap_or("");

		let Code = Parse_Status_Code(First)
			.ok_or_else(|| String::from("no HTTP status line"))?;

		if (200..400).contains(&Code) {
			Ok(())
		} else {
			Err(format!("status {Code}"))
		}
	};

	match tokio::time::timeout(Request_Timeout, Exchange).await {
		Ok(Result) => Result,

		Err(_) => Err(String::from("request timeout")),
	}
}

/// Extracts the numeric status code from an HTTP response status line.
pub fn Parse_Status_Code(Line: &str) -> Option<u16> {
	let mut Parts = Line.split_whitespace();

	let Version = Parts.next()?;

	if !Version.starts_with("HTTP/") {
		return None;
	}

	Parts.next()?.parse::<u16>().ok()
}

/// Splits a plain `http://host[:port][/path]` URL into `(Host, Port, Path)`.
pub fn Parse_HTTP_URL(URL: &str) -> Result<(String, u16, String), String> {
	let Rest = URL
		.strip_prefix("http://")
		.ok_or_else(|| format!("unsupported readiness URL scheme: {URL}"))?;

	let (Authority, Path) = match Rest.find('/') {
		Some(Index) => (&Rest[..Index], &Rest[Index..]),

		None => (Rest, "/"),
	};

	let (Host, Port) = if let Some(Stripped) = Authority.strip_prefix('[') {
		let (Host, Tail) = Stripped
			.split_once(']')
			.ok_or_else(|| format!("invalid readiness URL authority: {URL}"))?;

		let Port = if Tail.is_empty() {
			80
		} else if let Some(Text) = Tail.strip_prefix(':') {
			Text.parse::<u16>()
				.map_err(|_| format!("invalid readiness URL port: {URL}"))?
		} else {
			return Err(format!("invalid readiness URL authority: {URL}"));
		};

		(Host.to_string(), Port)
	} else if let Some((Host, Text)) = Authority.rsplit_once(':') {
		let Port = Text
			.parse::<u16>()
			.map_err(|_| format!("invalid readiness URL port: {URL}"))?;

		(Host.to_string(), Port)
	} else {
		(Authority.to_string(), 80)
	};

	if Host.is_empty() {
		return Err(format!("readiness URL has no host: {URL}"));
	}

	Ok((Host, Port, Path.to_string()))
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Parse_HTTP_Status_Lines_And_Refuse_Garbage() {
		assert_eq!(Parse_Status_Code("HTTP/1.1 200 OK"), Some(200));

		assert_eq!(Parse_Status_Code("HTTP/1.0 304 Not Modified"), Some(304));

		assert_eq!(
			Parse_Status_Code("HTTP/1.1 503 Service Unavailable"),
			Some(503)
		);

		assert_eq!(Parse_Status_Code("garbage"), None);

		assert_eq!(Parse_Status_Code("HTTP/1.1 abc"), None);

		assert_eq!(Parse_Status_Code(""), None);
	}

	#[test]
	fn Parse_HTTP_URL_Into_Host_Port_And_Path_And_Refuse_Invalid() {
		assert_eq!(
			Parse_HTTP_URL("http://127.0.0.1:4123/"),
			Ok((String::from("127.0.0.1"), 4123, String::from("/")))
		);

		assert_eq!(
			Parse_HTTP_URL("http://localhost/health?x=1"),
			Ok((String::from("localhost"), 80, String::from("/health?x=1")))
		);

		assert_eq!(
			Parse_HTTP_URL("http://[::1]:9000/"),
			Ok((String::from("::1"), 9000, String::from("/")))
		);

		assert!(Parse_HTTP_URL("https://127.0.0.1:1/").is_err());

		assert!(Parse_HTTP_URL("http:///missing-host").is_err());

		assert!(Parse_HTTP_URL("http://127.0.0.1:notaport/").is_err());
	}
}

use std::time::Duration;
