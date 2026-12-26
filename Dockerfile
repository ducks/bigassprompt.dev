FROM rust:1.100-slim-bookworm AS builder
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --locked --release --bin bap

FROM debian:bookworm-slim
COPY --from=builder /src/target/release/bap /usr/local/bin/bap
WORKDIR /project
USER 65532:65532
ENTRYPOINT ["bap"]
