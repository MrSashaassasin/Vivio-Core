FROM rust:slim AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/vivio-bridge /usr/local/bin/vivio-bridge
ENV VIVIO_DATA_PATH=/data/vivio_store.json
ENV PORT=8765
VOLUME ["/data"]
EXPOSE 8765
CMD ["vivio-bridge", "serve"]
