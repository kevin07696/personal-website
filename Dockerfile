FROM rust:latest AS builder

WORKDIR /app

# Cache dependency build — only rebuilds when Cargo.toml/Cargo.lock change
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main(){}" > src/main.rs && cargo build --release && rm -rf src

# Build actual source — only this layer rebuilds on code changes
COPY src/ src/
COPY templates/ templates/
COPY demos/ demos/
COPY askama.toml ./
RUN touch src/main.rs && cargo build --release

FROM gcr.io/distroless/cc-debian12

WORKDIR /app
COPY --from=builder /app/target/release/portfolio .
COPY templates/ templates/
COPY static/ static/
COPY content/ content/

ENV PORT=8080
EXPOSE 8080

CMD ["./portfolio", "-p", "8080"]
