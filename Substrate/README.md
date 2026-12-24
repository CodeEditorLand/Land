# Substrate

The shared substrate library: domain-neutral crates every Element may depend on
through its own `Cargo.toml`. `Kernel` is the common bottom library. The 23
crates are `Composite`, `Compositional`, `Connective`, `Console`,
`Constructive`, `Eliminate`, `Evidential`, `Fact`, `Factory`, `Hosted`,
`Identity`, `Kernel`, `Lexical`, `Operational`, `Projective`, `Pulse`, `Rail`,
`Reactive`, `Spatial`, `Store`, `Style`, `Syntactic` and `Tabular`; `Factory`
owns the nested `Lexeme` proc-macro crate.

Rules:

- Substrate libraries carry no `Tauri` dependency; `redb` stays in `Store` and
  `Tabular`, and `OXC` parsing in `Eliminate`, `Style` and `Syntactic`. Element,
  Store, product and author names stay out of substrate APIs.
- `Hosted` owns the shared filesystem, JSON and Rust-source helpers (`walkdir`,
  `serde_json`, `quote`, `syn`).
- An Element depends on `Substrate/*` and on facts in the store, never on
  another Element.
- A substrate is extracted on its second consumer, with a behavioural or
  byte-identical gate.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)
