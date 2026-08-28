FROM rust:1.98-slim as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/chronos-core /app/chronos-core
EXPOSE 8080
CMD ["./chronos-core"]
