# Security Policy for Land Ecosystem Elements

[README.md](README.md) -
[Documentation/GitHub/README.md](Documentation/GitHub/README.md)

The [`Land`][Land] 🏞️ development team and the community of contributors are
deeply committed to the security of all software components within the
[`Land`][Land] 🏞️ Code Editor ecosystem. We value the community's efforts in
identifying and responsibly disclosing security vulnerabilities. This document
outlines the unified security policy and reporting process for this specific
`Element`, which is an integral part of the broader [`Land`][Land] 🏞️ project.

Your vigilance and responsible reporting help us maintain a safe and trustworthy
environment for all users and developers. Please adhere to this policy to ensure
that your findings are addressed effectively and efficiently.

> [!IMPORTANT]
>
> Report privately by email to
> [Security@Editor.Land](mailto:Security@Editor.Land), never through a public
> issue or pull request.

---

## Table of Contents 📑

1. [Guiding Principles](#guiding-principles)
2. [Scope of this Policy](#scope-of-this-policy)
3. [Supported Versions](#supported-versions)
4. [Reporting a Security Vulnerability](#reporting-a-security-vulnerability)
5. [Our Vulnerability Management Process](#our-vulnerability-management-process)
6. [Confidentiality](#confidentiality)
7. [Scope Exclusions (What Not to Report Here)](#scope-exclusions-what-not-to-report-here)
8. [Questions & Contact](#questions--contact)

---

## Guiding Principles 🧭

- **Proactive Security:** We strive to build security into our software from the
  ground up.
- **Responsible Disclosure:** We encourage private reporting of vulnerabilities
  to prevent premature public exposure that could put users at risk.
- **Timely Response:** We are committed to acknowledging, investigating, and
  addressing reported vulnerabilities in a timely manner.
- **Transparency:** We aim to be transparent about vulnerabilities once they are
  resolved, often through security advisories and crediting reporters.
- **Collaboration:** We believe in working collaboratively with security
  researchers and the community.

## Scope of this Policy 🎯

This security policy applies to vulnerabilities discovered within:

1. **The codebase of this specific [`Land`][Land] 🏞️ `Element` repository.**
   This includes all source code, build scripts, and configuration files
   contained herein.

2. **Direct dependencies explicitly managed and bundled by this `Element`.**

3. **The interaction points and APIs this `Element` exposes to other
   [`Land`][Land] 🏞️ `Element`s or to the end-user through the [`Land`][Land] 🏞️
   application.**

Vulnerabilities in third-party libraries that are general dependencies (e.g., a
widely used open-source library not uniquely modified or configured by this
`Element`) should ideally be reported to the maintainers of those libraries
first.

However, if such a vulnerability directly and significantly impacts the security
of this `Element` or the [`Land`][Land] 🏞️ ecosystem through its usage in this
`Element`, please report it to us as well.

We will assess how to mitigate it within our project:

- Updating the dependency
- Applying a workaround
- Temporarily disabling affected functionality

**Examples of vulnerabilities relevant to [`Land`][Land] 🏞️ `Element`s might
include (but are not limited to):**

- **Remote Code Execution (`RCE`):** If an `Element` allows untrusted input to
  execute arbitrary code.
- **Privilege Escalation:** If an `Element` allows an unprivileged component or
  extension to gain higher privileges within the [`Land`][Land] 🏞️ application
  or on the user's system.
- **Information Disclosure:** If an `Element` improperly exposes sensitive user
  data, configuration details, or system information.
- **Cross-Site Scripting (`XSS`):** Particularly relevant for UI-focused
  `Element`s (like [`Sky`][Sky] 🌌 or [`Wind`][Wind] 🍃's preload environment if
  it renders `HTML` content) where untrusted data could be injected into web
  views.
- **Denial of Service (`DoS`):** If an `Element` can be made unresponsive or
  crash due to specially crafted input or excessive resource consumption.
- **Path Traversal/Arbitrary File Access:** For `Element`s interacting with the
  filesystem (like [`Mountain`][Mountain] ⛰️'s FS handlers), ensuring that path
  inputs are properly sanitized.
- **Insecure `IPC`/Communication:** For `Element`s involved in inter-process
  communication ([`Vine`][Vine] 🌿, [`Mountain`][Mountain] ⛰️'s `Track`,
  [`Echo`][Echo] 📣, [`Mist`][Mist] 🌫️), vulnerabilities in the protocol or
  handling of messages.
- **Sandbox Escapes:** For `Element`s designed to run untrusted code (like
  [`Cocoon`][Cocoon] 🦋 or [`Grove`][Grove] 🌳), vulnerabilities that allow code
  to escape its intended sandbox.
- **Authentication/Authorization Flaws:** If any `Element` implements access
  control mechanisms, flaws in these systems.
- **Data Integrity Issues:** If an `Element` allows unauthorized modification of
  critical data or configuration.

### Where These Risks Live in the Tree 🗺️

The categories above are not abstract. Each one maps to code you can open, and
naming that code makes a report easier to route to the right maintainer.

**[`Element/Wind/Source/Preload.ts`](https://github.com/CodeEditorLand/Wind/tree/Current/Source/Preload.ts)**

```ts
const ipcRenderer = {
	send: (channel: string, ...args: unknown[]) => {
		emit(channel, args.length === 1 ? args[0] : args);
	},
```

> [!NOTE]
>
> This is the preload bridge a renderer-side `XSS` would reach first, so include
> the channel name in any report against it.

**[`Element/Mountain/Configuration/Source/FileSystem/Struct.rs`](https://github.com/CodeEditorLand/Mountain/tree/Current/Configuration/Source/FileSystem/Struct.rs)**

```rust
/// Native read-only tree-view provider for the workspace file explorer.
pub struct Struct {
	/// Tauri app handle used to reach the application runtime.
	AppicationHandle:AppHandle,
}
```

> [!NOTE]
>
> This is the workspace tree-view provider. The `file:*` handlers that back
> [`Mountain`][Mountain] ⛰️'s FS operations live under
> [`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Native/FileSystem`](https://github.com/CodeEditorLand/Mountain/tree/Current/Configuration/Source/IPC/WindServiceHandlers/Native/FileSystem),
> where path traversal would surface.

**[`Element/Mountain/Configuration/Source/IPC/TauriIPCServer/Security/SecureMessageChannel.rs`](https://github.com/CodeEditorLand/Mountain/tree/Current/Configuration/Source/IPC/TauriIPCServer/Security/SecureMessageChannel.rs)**

```rust
/// AES-256-GCM and HMAC-SHA256 channel for IPC messages.
pub struct Struct {
	/// AES-256-GCM key used to seal and open messages.
	pub(in crate::IPC::TauriIPCServer) encryption_key:LessSafeKey,

	/// 32-byte HMAC-SHA256 key used to authenticate ciphertext.
	pub(in crate::IPC::TauriIPCServer) hmac_key:Vec<u8>,
}
```

> [!NOTE]
>
> The encrypted `IPC` channel carries an `AES-256-GCM` key and an `HMAC` key, so
> report key handling and message forgery findings here.

**[`Element/Grove/Configuration/Source/WASM/Engine/Runtime/Contract/WASMConfig.rs`](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/WASM/Engine/Runtime/Contract/WASMConfig.rs)**

```rust
/// Configuration for the WASM runtime
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// Memory limit in MB for WASM modules
	pub memory_limit_mb:u64,

	/// Maximum execution time in milliseconds
	pub max_execution_time_ms:u64,

	/// Enable WASI (WebAssembly System Interface)
	pub enable_wasi:bool,

	/// Enable debugging support
	pub enable_debug:bool,

	/// Allow WASM modules to spawn threads
	pub allow_threads:bool,

	/// Allow WASM modules to access host memory
	pub allow_host_memory:bool,

	/// Enable fuel metering for execution limits
	pub enable_fuel_metering:bool,

	/// WASI preview1 capability grants; denied by default.
	pub wasi_capabilities:WasiCapabilities,

	/// Request lazy compilation (advisory: wasmtime 52 compiles eagerly).
	pub lazy_compilation:bool,

	/// Enable the engine-wide wasmtime compilation cache.
	pub enable_cache:bool,

	/// Directory for the wasmtime compilation cache. A relative path is
	/// resolved against the process working directory.
	pub cache_dir:Option<PathBuf>,

	/// Optimize compiled code; `false` compiles at `OptLevel::None`.
	pub optimized:bool,
}
```

> [!NOTE]
>
> These fields bound a `WASM` module's memory and runtime, and a sandbox escape
> is a failure of exactly those bounds.

> [!WARNING]
>
> Two names in the list above need care when you file. `Track` is not a separate
> `Element`: it is the dispatcher module at
> [`Element/Mountain/Configuration/Source/Track`](https://github.com/CodeEditorLand/Mountain/tree/Current/Configuration/Source/Track),
> so route those reports to [`Mountain`][Mountain] ⛰️. [`Grove`][Grove] 🌳 is an
> active `Element`: its
> [`Host`](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/Host)
> and
> [`WASM`](https://github.com/CodeEditorLand/Grove/tree/Current/Configuration/Source/WASM)
> modules live under `Element/Grove/Configuration/Source`, so sandbox findings
> against it are in scope.

## Supported Versions 🗂️

We are committed to providing security updates for the following versions of
this [`Land`][Land] 🏞️ `Element`:

| Version Category                 | Supported          | Notes                                                                                                                                                                                          |
| -------------------------------- | ------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Current` Branch / Latest Commit | :white_check_mark: | Actively developed version; security fixes are typically applied here first.                                                                                                                   |
| Latest Tagged Pre-release        | :white_check_mark: | If pre-releases are used, the latest one is generally supported.                                                                                                                               |
| Latest Stable Release            | :white_check_mark: | The most recent officially "released" version of this `Element`, if applicable (some `Element`s may only exist on `Current`).                                                                  |
| Previous Stable Releases         | :x:                | Generally, only the latest stable release is supported. Critical vulnerabilities in widely used older stable versions might be considered on a case-by-case basis, but this is not guaranteed. |
| End-of-Life (`EOL`) Versions     | :x:                | Versions explicitly marked as `EOL` are not supported.                                                                                                                                         |

Please ensure you are testing against and reporting vulnerabilities for a
supported version. Reports for unsupported versions might not be prioritized or
addressed. If unsure, please report against the `Current` branch.

**[`.github/dependabot.yml`](https://github.com/CodeEditorLand/Land/tree/Current/.github/dependabot.yml)**

```yaml
- package-ecosystem: "cargo"
  directory: "/"
  schedule:
      interval: "daily"
```

> [!NOTE]
>
> Dependency advisories reach the `Current` branch through this daily
> `Dependabot` schedule, which also covers `npm`, `pip` and `github-actions`.

## Reporting a Security Vulnerability 📮

**IMPORTANT: DO NOT report security vulnerabilities through public `GitHub`
issues, pull requests, or discussion forums for this repository.**

Public disclosure of a vulnerability before a fix is available can put the
[`Land`][Land] 🏞️ ecosystem and its users at risk.

**To report a security vulnerability, please send a detailed email to our
central security address:**

> > [Security@Editor.Land](mailto:Security@Editor.Land) <<

Please make sure your email includes:

### What Is Affected 🏷️

1. **Subject Line:** Clearly indicate it's a security vulnerability report and,
   if known, the affected `Element`. Example:
   `Security Vulnerability Report: [Element Name] - [Brief Vulnerability Type]`

2. **Element Name:** The specific [`Land`][Land] 🏞️ `Element` repository this
   vulnerability pertains to (e.g., "[`Wind`][Wind] 🍃",
   "[`Mountain`][Mountain] ⛰️", "[`Cocoon`][Cocoon] 🦋").

3. **Affected Version(s):** The specific version(s) or commit hash(es) of the
   `Element` where the vulnerability was identified.

4. **Vulnerability Type:** A classification of the vulnerability (e.g., `RCE`,
   `XSS`, Path Traversal, Information Disclosure).

### What Happens and How to Trigger It 🧪

5. **Detailed Description:** A clear, concise, and comprehensive explanation of
   the vulnerability. What is it? How does it work?

6. **Steps to Reproduce (Proof of Concept):** This is crucial. Provide detailed,
   step-by-step instructions that allow us to reproduce the vulnerability
   reliably.
    - Include any necessary setup, configuration, specific inputs, or code
      snippets.
    - A minimal, self-contained `PoC` is highly preferred.

7. **Potential Impact:** Describe the potential consequences if this
   vulnerability is exploited (e.g., "An attacker could read arbitrary files,"
   "This could lead to application crash," "Sensitive user tokens could be
   stolen").

8. **Environment Details (if relevant):** Operating System, browser version (for
   UI `Element`s), specific configurations of [`Land`][Land] 🏞️ or the
   `Element`.

### How We Reach You Afterwards ✉️

9. **Your Contact Information:** Your name/alias and an email address for
   follow-up communication. This is essential for us to ask clarifying
   questions.

10. **Disclosure Intentions:** Please state if you have any intentions or
    timelines for public disclosure. We strongly prefer to coordinate disclosure
    once a fix is available.

11. **Credit/Acknowledgement:** Let us know if and how you would like to be
    credited if the vulnerability is confirmed and fixed.

Providing as much detail as possible will help us investigate and respond more
quickly.

```mermaid
sequenceDiagram
    participant R as Reporter
    participant S as Security@Editor.Land
    participant M as Element Maintainers
    R->>S: Private report with 11 details
    S->>R: Acknowledge within 3 business days
    S->>M: Route to affected Element
    M->>S: Triage and validate within 7-10 days
    S->>R: Coordinate disclosure after fix
```

## Our Vulnerability Management Process ⚙️

Upon receiving your private vulnerability report at
[Security@Editor.Land](mailto:Security@Editor.Land), we will follow this
process:

### Intake and Triage 📥

1. **Acknowledgement (within 3 business days):** We will send an email
   acknowledging receipt of your report.

2. **Initial Triage & Validation (within 7-10 business days of
   acknowledgement):**
    - Our security team and relevant `Element` maintainers will review your
      report to understand and attempt to reproduce the vulnerability.
    - We will make an initial assessment of the vulnerability's validity and
      potential severity.
    - We may contact you for additional information or clarification during this
      phase.

### Investigation and Fix 🔧

3. **In-Depth Investigation & Remediation Planning:**
    - If the vulnerability is confirmed, we will conduct a more thorough
      investigation to understand its full scope and impact.
    - We will prioritize the vulnerability based on its severity and begin
      planning and developing a fix. The timeline for a fix can vary
      significantly based on complexity.

4. **Communication & Updates:** We will strive to keep you informed of our
   progress, especially regarding significant milestones like confirmation, fix
   development, and planned release of the fix.

5. **Fix Development & Testing:** A patch will be developed, reviewed, and
   tested.

### Coordinated Disclosure 🫱🏻‍🫲🏿

6. **Coordinated Disclosure:** Once a fix is ready and deployed (e.g., merged to
   `Current` or included in an upcoming release), we will coordinate with you on
   the public disclosure of the vulnerability.
    - This may involve a `GitHub` Security Advisory, release notes, and
      appropriate credit to you as the reporter (if desired).
    - We generally request a period of 90 days for remediation before public
      disclosure, but this can be negotiated based on the circumstances.

## Confidentiality 🔒

We will treat your report and all communications as confidential. We will not
share information about the vulnerability with third parties without your
permission, except as necessary to investigate and remediate the issue (e.g.,
with core maintainers of an affected upstream dependency).

## Scope Exclusions (What Not to Report Here) 🚫

- **Denial of Service (`DoS`) on Public Infrastructure:** Please do not perform
  `DoS` testing against any public [`Land`][Land] 🏞️ project infrastructure
  (e.g., websites, build servers).
- **Social Engineering:** Reports of successful social engineering (e.g.,
  phishing of project members) are out of scope for this code vulnerability
  policy.
- **Missing Security Best Practices (without exploitable impact):** For example,
  missing `HTTP` security headers on a non-sensitive static documentation site,
  unless you can demonstrate a direct exploitable vulnerability. Such issues are
  better raised as regular `GitHub` issues for improvement.
- **Reports from Automated Scanners:** While scanner results can be helpful
  starting points, please manually validate findings and provide a proof of
  concept demonstrating actual exploitability. Generic scanner output without
  context is unlikely to be acted upon as a priority security issue.
- **Self-`XSS`:** Cross-Site Scripting vulnerabilities that require the victim
  to paste code into their own browser console or modify their own client-side
  environment are generally not considered high-impact unless a plausible attack
  vector is demonstrated.
- **Issues requiring physical access to an unlocked device.**

When in doubt, please err on the side of reporting to
[Security@Editor.Land](mailto:Security@Editor.Land).

## Questions & Contact 💬

For any questions regarding this security policy or the vulnerability reporting
process for any [`Land`][Land] 🏞️ Ecosystem `Element`, please contact us at
[Security@Editor.Land](mailto:Security@Editor.Land).

Thank you for your commitment to helping us make the [`Land`][Land] 🏞️ Code
Editor ecosystem more secure for everyone.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Water]: https://github.com/CodeEditorLand/Water
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker
