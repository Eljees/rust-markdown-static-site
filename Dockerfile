# syntax=docker/dockerfile:1
FROM rust:1-slim AS builder
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release --bin mdsite

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/mdsite /usr/local/bin/mdsite
WORKDIR /site
EXPOSE 3000
ENTRYPOINT ["mdsite"]
CMD ["serve", "--host", "0.0.0.0", "--port", "3000"]
