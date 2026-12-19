# Substrate

The shared substrate library: domain-neutral crates every Element may depend on
through its own `Cargo.toml`. `Kernel` is the common bottom library; all shared
crates now live here (`Composite`, `Connective`, `Console`, `Constructive`,
`Evidential`, `Fact`, `Factory`, `Hosted`, `Lexeme`, `Kernel`, `Lexical`,
`Pulse`, `Rail`, `Store`, `Syntactic`, `Tabular`). The substrate split
(`Reactive`, `Operational`, `Compositional`, `Normative`, `Projective`, etc.) is
the remaining decomposition.

Rules:

- No Element, Store, product or author names; no redb, Tauri or OXC in a
  substrate library. `Hosted` is the one owner for filesystem, JSON and
  Rust-source helpers (`walkdir`, `serde_json`, `quote`, `syn`).
- An Element depends on `Substrate/*` and on facts in the store, never on
  another Element.
- A substrate is extracted on its second consumer, with a behavioural or
  byte-identical gate.
