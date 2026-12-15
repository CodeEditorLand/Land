FROM rust:1.99-bookworm AS Build
WORKDIR /Source

RUN cargo install topcoat-cli --version 0.12.1 --locked

COPY . .
RUN cargo build --release --bin REPLViewer \
 && topcoat asset bundle --release --bin REPLViewer

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=Build /Source/target/release/REPLViewer /usr/local/bin/REPLViewer
COPY --from=Build /Source/target/release/assets /usr/local/bin/assets
ENV HOST=0.0.0.0 PORT=4400
EXPOSE 4400
ENTRYPOINT ["/usr/local/bin/REPLViewer"]
