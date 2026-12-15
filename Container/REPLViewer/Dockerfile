FROM rust:1.99-bookworm AS Build
WORKDIR /Source
COPY . .
RUN cargo build --release --manifest-path Cargo.toml

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=Build /Source/target/release/REPLViewer /usr/local/bin/REPLViewer
ENV HOST=0.0.0.0 PORT=4400
EXPOSE 4400
ENTRYPOINT ["/usr/local/bin/REPLViewer"]
