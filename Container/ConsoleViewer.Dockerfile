# The ConsoleViewer image. `Maintain Console --Publish` projects this document into
# Container/ConsoleViewer.Dockerfile, which is the file the compose stack builds;
# edit it here.
#
# The build context is the Land root (Container/Console.yaml's `context: ..`):
# the crate has a path dependency on the vendored bbtree crate, which a context
# of Container/ConsoleViewer alone cannot reach.

# Both stages are the same Debian release on purpose: the binary is linked
# against the build image's glibc, and a runtime stage one release behind fails
# at exec with `GLIBC_2.38 not found` rather than at build time.
FROM rust:1-slim-trixie AS build

WORKDIR /src

COPY Container/ConsoleViewer/Cargo.toml ./Container/ConsoleViewer/Cargo.toml

COPY Container/ConsoleViewer/Cargo.lock ./Container/ConsoleViewer/Cargo.lock

COPY Container/ConsoleViewer/Source ./Container/ConsoleViewer/Source

# The one path dependency: `Container/ConsoleViewer/Cargo.toml` names
# `../../Dependency/Development/Dependency/bbtree/bbtree`. The crate's manifest
# reads `../README.md`, so its sibling README travels with it.
COPY Dependency/Development/Dependency/bbtree/README.md ./Dependency/Development/Dependency/bbtree/README.md

COPY Dependency/Development/Dependency/bbtree/bbtree ./Dependency/Development/Dependency/bbtree/bbtree

WORKDIR /src/Container/ConsoleViewer

# This crate is its own workspace and commits its Cargo.lock, so `--locked`
# pins the resolved dependency graph for the image build.
RUN cargo build --release --locked --bin ConsoleViewer --bin Bundle

# The bundle is keyed by hashes baked into the binary just built, so it has to
# be written from that binary and no other.
RUN ./target/release/Bundle ./target/release/ConsoleViewer ./target/release/assets

FROM debian:trixie-slim

RUN useradd --create-home --uid 10001 viewer

WORKDIR /app

# `AssetBundle::load` reads `assets` beside the executable.
COPY --from=build /src/Container/ConsoleViewer/target/release/ConsoleViewer ./ConsoleViewer

COPY --from=build /src/Container/ConsoleViewer/target/release/assets ./assets

USER viewer

# `topcoat::start` binds 127.0.0.1 unless HOST says otherwise, and a loopback
# bind inside a container publishes nothing.
ENV HOST=0.0.0.0

ENV PORT=4400

EXPOSE 4400

ENTRYPOINT ["/app/ConsoleViewer"]
