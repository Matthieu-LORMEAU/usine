# ---- Rust backend: cached deps (cargo-chef) + tiny distroless runtime ----
FROM rust:1.100-slim-trixie AS chef
RUN cargo install cargo-chef --locked --version 0.1.78
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --locked --recipe-path recipe.json
COPY . .
# SQLx checks queries at compile time; there is no database here, so it uses the committed
# .sqlx/ cache (`cargo sqlx prepare`). Migrations are embedded into the binary.
ENV SQLX_OFFLINE=true
RUN cargo build --release --locked -p api --bin api

# Distroless: no shell, no package manager, runs as non-root
FROM gcr.io/distroless/cc-debian13:nonroot
COPY --from=builder /app/target/release/api /api
EXPOSE 8080
HEALTHCHECK --interval=10s --timeout=3s --start-period=5s --retries=3 CMD ["/api", "healthcheck"]
ENTRYPOINT ["/api"]
