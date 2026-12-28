# rust-toolchain.toml picks the exact Rust version.
FROM rust:slim-trixie AS build
WORKDIR /src
COPY rust-toolchain.toml .
RUN rustup toolchain install
COPY . .
# Two jobs, so that a build leaves room for whatever else the host runs.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked --jobs 2 -p catfish-server \
    && cp target/release/catfish-server /catfish-server

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends curl && rm -rf /var/lib/apt/lists/*
COPY --from=build /catfish-server /usr/local/bin/
USER nobody
EXPOSE 8080
CMD ["catfish-server"]
