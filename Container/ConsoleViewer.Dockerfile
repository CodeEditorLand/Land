# The ConsoleViewer image. `Maintain Console --Publish` projects this document into
# Container/ConsoleViewer.Dockerfile, which is the file the compose stack builds;
# edit it here.

# Both stages are the same Debian release on purpose: the binary is linked
# against the build image's glibc, and a runtime stage one release behind fails
# at exec with `GLIBC_2.38 not found` rather than at build time.
FROM rust:1-slim-trixie AS build

WORKDIR /src

COPY Cargo.toml Cargo.lock ./

COPY Source ./Source

RUN cargo build --release --locked --bin ConsoleViewer --bin Bundle

# The bundle is keyed by hashes baked into the binary just built, so it has to
# be written from that binary and no other.
RUN ./target/release/Bundle ./target/release/ConsoleViewer ./target/release/assets

FROM debian:trixie-slim

RUN useradd --create-home --uid 10001 viewer

WORKDIR /app

# `AssetBundle::load` reads `assets` beside the executable.
COPY --from=build /src/target/release/ConsoleViewer ./ConsoleViewer

COPY --from=build /src/target/release/assets ./assets

USER viewer

# `topcoat::start` binds 127.0.0.1 unless HOST says otherwise, and a loopback
# bind inside a container publishes nothing.
ENV HOST=0.0.0.0

ENV PORT=4400

EXPOSE 4400

ENTRYPOINT ["/app/ConsoleViewer"]
