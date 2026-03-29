FROM rust:latest AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src/ src/
COPY templates/ templates/

RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/portfolio .
COPY templates/ templates/
COPY static/ static/
COPY content/ content/

ENV PORT=8080
EXPOSE 8080

CMD ["./portfolio", "-p", "8080"]
