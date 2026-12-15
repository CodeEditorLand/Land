FROM rust:1.99-bookworm AS Build
WORKDIR /Source

# Dependency layer: compile topcoat/tokio against a stub binary so source
# edits do not re-download or re-compile the dependency graph.
COPY Cargo.toml Cargo.lock ./
RUN mkdir -p Source \
 && printf 'fn main() {}\n' > Source/Main.rs \
 && cargo build --release --bin REPLViewer

COPY Source ./Source
RUN touch Source/Main.rs \
 && cargo build --release --bin REPLViewer

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=Build /Source/target/release/REPLViewer /usr/local/bin/REPLViewer
ENV HOST=0.0.0.0 PORT=4400
EXPOSE 4400
ENTRYPOINT ["/usr/local/bin/REPLViewer"]
