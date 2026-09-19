# ANTI-SLOP — Search for signal, not sludge

A provenance-aware search engine for high-signal web content. Ranks by relevance,
provenance, evidence, originality, and information density — not SEO optimization.

> The synthetic-content model is one signal among many. It is a likelihood estimate,
> never proof of authorship.

## Quickstart

```bash
docker compose up -d        # postgres, redis, qdrant, minio, ml, prometheus
sqlx migrate run --source migrations
cargo run -p anti-slop-server   # API on :3001
cd apps/web && pnpm install && pnpm dev  # UI on :3000
```

Or: `make demo`.

## Architecture

```
Next.js UI -> Rust/Axum API -> Postgres + Redis + Qdrant
                              -> Ranking engine (features + provenance + ML)
Ingestion: seed URLs -> crawler -> parser -> dedup -> features -> embed -> index
```

See `docs/architecture/ARCHITECTURE.md`, `docs/ranking/RANKING.md`, `docs/ml/ML.md`.

## API

- `GET /health`, `/ready`
- `GET /api/v1/search?q=&mode=&source_type=&min_quality=&max_synthetic=&max_seo_noise=`
- `GET /api/v1/documents/:id`, `/analysis`, `/provenance`
- `GET /api/v1/domains/:domain`
- `POST /api/v1/feedback`

## CLI

```bash
cargo run -p anti-slop-cli -- search "RAG evaluation"
cargo run -p anti-slop-cli -- crawl https://example.com
cargo run -p anti-slop-cli -- evaluate
```

## Evaluation

See `docs/EVALUATION.md` and `datasets/evaluation/benchmark_queries.json`.
Compare BM25-only vs dense-only vs hybrid vs hybrid+rerank vs Anti-Slop ranking
with NDCG@10, MRR, Recall@10, Precision@10.
