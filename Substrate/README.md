# Substrate

The shared substrate library: domain-neutral crates every Element may depend on
through its own `Cargo.toml`. `Kernel` is the common bottom library; all shared
crates now live here (`Composite`, `Connective`, `Console`, `Constructive`,
`Evidential`, `Fact`, `Factory`, `Lexeme`, `Kernel`, `Lexical`, `Pulse`, `Rail`,
`Store`, `Syntactic`, `Tabular`). The substrate split (`Reactive`, `Operational`,
`Compositional`, `Normative`, `Projective`, `Hosted`, etc.) is the remaining
decomposition.

Rules:

- No Element, Store, product or author names; no I/O, redb, Tauri, syn/OXC or
  proc-macro tokens in a substrate library.
- An Element depends on `Substrate/*` and on facts in the store, never on
  another Element.
- A substrate is extracted on its second consumer, with a behavioural or
  byte-identical gate.
