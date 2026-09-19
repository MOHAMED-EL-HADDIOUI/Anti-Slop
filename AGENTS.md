# AGENTS.md — Anti-Slop

Monorepo: Rust/Axum API + ranking pipeline (`crates/*`, `apps/api`, `workers/*`), Python FastAPI ML (`services/ml-classifier`), Next.js UI (`apps/web`). Rust must not depend on Python internals; Python is behind HTTP (`ML_SERVICE_URL`, default `:8001`). Full spec: `Anti-Slop — Production Build Specification.md`.

## Commands (Makefile is canonical; `justfile` is stale)

```bash
cp .env.example .env
docker compose up -d postgres redis qdrant minio   # full stack adds ml-service, prometheus, grafana
sqlx migrate run --source migrations
make dev        # API on :3001 (reads API_PORT)
make test lint  # == cargo test --workspace + pytest + vitest / clippy + ruff + next lint
```

- Single crate/test: `cargo test -p anti-slop-ranking [test_name]`; Rust: `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all`
- Web: `cd apps/web && pnpm dev|test|lint` (`vitest run`, `next lint`); e2e: `pnpm exec playwright test`
- ML: `cd services/ml-classifier && pytest -q`, `ruff check .`
- Windows smoke: `pwsh scripts/smoke.ps1` (needs API running); fixtures check: `pwsh scripts/seed.ps1`
- CLI: `cargo run -p anti-slop-cli -- search|crawl|analyze|domain|index|seed|evaluate|benchmark ...` (mostly stubs printing next step; `search` scores built-ins through the real ranking formula)

## Gotchas (agent would guess wrong)

- **Package ≠ binary names.** API package is `anti-slop-server` (binary `anti-slop-api`): run `cargo run -p anti-slop-server`. CLI package is `anti-slop-cli` (binary `antisloop`). `justfile dev` (`-p anti-slop-api`) is broken — use `make dev`.
- **API is demo-mode.** `apps/api/src/main.rs:demo_corpus()` serves in-memory docs from `datasets/fixtures/*.json` (else 4 hardcodeds). Postgres/Qdrant/Redis env vars load but are not yet wired to search; `GET /api/v1/documents/:id/analysis`, `/domains/:domain`, `/stats`, `/feedback` are stub/prototype. Don't assume DB round-trips work.
- **Config:** `crates/config/default.yaml` weights + `crates/config/src/lib.rs` (`AppConfig::from_env`, dotenvy). Ranking formula lives in `crates/ranking/src/lib.rs:final_score` (spec §32). Tune weights via config, never hardcode domain trust (rolling reputation only).
- **Migrations:** only `migrations/001_init.sql` (tables: documents, domains, authors, citations, crawl_jobs, etc.). Fixtures: `datasets/fixtures/{high_quality,slop_and_normal}.json`; eval queries: `datasets/evaluation/benchmark_queries.json`.

## Conventions (enforced)

- No `.unwrap()` in production paths; typed errors with context (`CONTRIBUTING.md`). Every feature: implementation + tests + docs.
- **Language rule (tested):** say `synthetic-content likelihood: elevated` + disclaimer "model estimate, not proof of authorship". Never `AI GENERATED`, `FAKE`, `100% HUMAN` — see `labels_for`/`explain` and `labels_never_claim_definitive_authorship` test.
- Ranking invariants live as unit tests in `crates/ranking/src/lib.rs` (§48 A-beats-B fixture, §51 AI-assisted paper can still rank high, SEO page ranks low). Add/extend these when touching scoring.
- Crawler defaults: 32 total / 2 per-domain, 15s timeout, 3 retries, `respect_robots_txt=true`. Keep it respectful.
