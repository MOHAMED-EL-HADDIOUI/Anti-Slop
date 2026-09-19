.PHONY: dev test lint format crawl index evaluate benchmark e2e demo migrate seed

dev:
	docker compose up -d postgres redis qdrant minio
	cargo run -p anti-slop-server

test:
	cargo test --workspace
	cd services/ml-classifier && pytest -q
	cd apps/web && pnpm test

lint:
	cargo clippy --workspace --all-targets -- -D warnings
	cd services/ml-classifier && ruff check . && mypy app || true
	cd apps/web && pnpm lint

format:
	cargo fmt --all
	cd apps/web && pnpm format

migrate:
	sqlx migrate run --source migrations

seed:
	cargo run -p anti-slop-cli -- seed --fixtures datasets/fixtures

crawl:
	cargo run -p anti-slop-cli -- crawl --seeds datasets/domains/seed_domains.yaml

index:
	cargo run -p anti-slop-cli -- index --all

evaluate:
	cargo run -p anti-slop-cli -- evaluate

benchmark:
	cargo run -p anti-slop-cli -- benchmark ranking

e2e:
	cd apps/web && pnpm exec playwright test

demo: migrate seed
	docker compose up -d
	@echo "Anti-Slop demo ready: web http://localhost:3000 api http://localhost:3001"
