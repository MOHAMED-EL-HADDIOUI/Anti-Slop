set dotenv-load := true

dev:
  docker compose up -d postgres redis qdrant minio
  cargo run -p anti-slop-api

test:
  cargo test --workspace

lint:
  cargo clippy --workspace --all-targets -- -D warnings

format:
  cargo fmt --all

demo:
  sqlx migrate run --source migrations
  cargo run -p anti-slop-cli -- seed --fixtures datasets/fixtures
  docker compose up -d
