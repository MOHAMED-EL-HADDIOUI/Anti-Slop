<div align="center">

<img src="docs/logo.svg" alt="Anti-Slop logo" width="120" />

# ANTI-SLOP

### Search for signal, not sludge.

A provenance-aware search engine that ranks web content by **relevance, provenance, evidence, originality, and information density** — never by SEO muscle.

[![Rust](https://img.shields.io/badge/rust-axum-orange?logo=rust)](crates/)
[![Python](https://img.shields.io/badge/python-fastapi-blue?logo=python)](services/ml-classifier/)
[![Next.js](https://img.shields.io/badge/web-next.js-black?logo=next.js)](apps/web/)
[![Docker](https://img.shields.io/badge/infra-docker-2496ED?logo=docker)](docker-compose.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

[Quickstart](#-quickstart) · [How it works](#-how-it-works) · [API](#-api) · [Ranking](#-ranking-explained) · [Evaluation](#-evaluation) · [Contributing](#-contributing)

> The synthetic-content model is one signal among many — a likelihood estimate, **never proof of authorship**.

</div>

---

## The problem

The modern web rewards pages optimized for ranking, not for informing: content farms, affiliate filler, scraped summaries, keyword-stuffed "ultimate guides", and low-information synthetic filler. Conventional search can't tell a measured engineering postmortem from a spun listicle — so the listicle wins.

## The answer

Anti-Slop flips the ranking philosophy. Every document is scored across independent quality dimensions, the score is **explainable per result**, and the system actively demotes manipulation:

| Rewarded | Penalized |
|---|---|
| Query relevance · semantic + lexical | SEO manipulation (stuffing, templated FAQs, doorway pages) |
| Provenance · closeness to the primary source | Synthetic-content likelihood (one signal, never a verdict) |
| Evidence density · citations, benchmarks, code, data | Ad/navigation noise vs. real content |
| Originality · near-duplicate and syndication detection | Content farming, duplicates, affiliate patterns |
| Human-expertise signals · experiments, failures, tradeoffs | Low information density |
| Cross-source corroboration | Rolling domain reputation decay |

Plus six search modes: **Balanced · Deep Research · Human Experience · Primary Sources · Fresh · Strict Anti-Slop**.

---

## 🔎 How it works

```mermaid
flowchart LR
    Q[User query] --> QA[Query analyzer\nembedding + lexical + intent]
    QA --> R[Dense + sparse\nretrieval]
    R --> F[RRF fusion]
    F --> FE[Feature extraction\nprovenance · density · evidence\noriginality · SEO noise · synthetic likelihood]
    FE --> RR[Reranker]
    RR --> S[Anti-Slop score\n+ explanation]
    S --> UI[Result cards\nwhy-this-ranks]
```

**Pipeline:** seed URLs → respectful crawler (`robots.txt`, per-domain limits) → parser (boilerplate stripped, citations preserved) → dedup (SimHash/MinHash) → features → embed → Qdrant index → explainable rank.

---

## ⚡ Quickstart

**Prerequisites:** Docker, Rust toolchain, `sqlx-cli`, Node + pnpm.

```bash
cp .env.example .env
docker compose up -d postgres redis qdrant minio   # full stack: + ml-service, prometheus, grafana

sqlx migrate run --source migrations
make dev                                            # API → http://localhost:3001

cd apps/web && pnpm install && pnpm dev             # UI  → http://localhost:3000
```

Or `make demo` for the one-shot seeded demo. Windows helpers: `pwsh scripts/smoke.ps1`, `pwsh scripts/seed.ps1`.

Try it:

```bash
curl "http://localhost:3001/api/v1/search?q=RAG%20evaluation&limit=3"
cargo run -p anti-slop-cli -- search "RAG evaluation"
```

---

## 📐 Architecture

**Rust owns the system** — API, search orchestration, crawling, features, ranking, dedup, indexing. **Python lives behind HTTP** (`ML_SERVICE_URL`, default `:8001`) for embeddings and the synthetic-content classifier. Rust never imports Python internals.

```
Next.js UI  →  Rust/Axum API  →  Postgres + Redis + Qdrant
                                 →  Ranking engine (features + provenance + ML)
Ingestion:  seed → crawl → parse → dedup → features → embed → index
```

| Layer | Location |
|---|---|
| API server (`anti-slop-server`) | `apps/api` |
| Pipeline crates (core, search, ranking, crawler, parser, provenance, features, dedup, storage, config, telemetry) | `crates/*` |
| Background workers (ingestion, crawling, feature-extraction, indexing) | `workers/*` |
| ML service (embeddings, synthetic-content likelihood, classification) | `services/ml-classifier` |
| Web UI | `apps/web` |
| Infra (Docker, K8s, Terraform, Prometheus/Grafana) | `infra/` |

Deep dives: [`docs/architecture/ARCHITECTURE.md`](docs/architecture/ARCHITECTURE.md) · [`docs/ranking/RANKING.md`](docs/ranking/RANKING.md) · [`docs/ml/ML.md`](docs/ml/ML.md) · [`docs/EVALUATION.md`](docs/EVALUATION.md)

---

## 📊 Ranking, explained

Every result ships with its reasoning — strengths, weaknesses, source type, and per-signal scores. The default weights (spec §32, all configurable in `crates/config/default.yaml`):

```
FinalScore =
    0.30·relevance + 0.15·provenance + 0.12·information_density
  + 0.10·evidence  + 0.08·originality + 0.07·expertise
  + 0.05·source_quality + 0.05·corroboration + 0.03·freshness
  − 0.10·synthetic_likelihood − 0.08·seo_manipulation − 0.05·ad_noise
```

Design guarantees, enforced by unit tests in `crates/ranking`:

- A high-quality AI-assisted paper can still rank **high** — evidence and provenance dominate.
- A human-written SEO farm page ranks **low** — no `human = good / AI = bad` bias.
- Labels say `Synthetic-content likelihood: elevated`, never `AI GENERATED` / `FAKE` / `100% HUMAN`.

---

## 🔌 API

| Method & path | Purpose |
|---|---|
| `GET /health`, `GET /ready` | Liveness / readiness |
| `GET /api/v1/search?q=&mode=&source_type=&min_quality=&max_synthetic=&max_seo_noise=` | Quality-ranked search |
| `GET /api/v1/documents/:id` | Document + quality signals |
| `GET /api/v1/documents/:id/analysis` | Full score breakdown + disclaimer |
| `GET /api/v1/domains/:domain` | Rolling domain reputation |
| `GET /api/v1/stats` | Corpus stats |
| `POST /api/v1/feedback` | Relevance feedback (feeds future learning-to-rank) |

> **Status note:** the API currently serves an in-memory demo corpus loaded from `datasets/fixtures/*.json` at boot. Postgres/Qdrant/Redis are provisioned but not yet wired into search — see `AGENTS.md`.

---

## 🧪 Evaluation

Quality is measured, not asserted. Benchmark queries live in `datasets/evaluation/benchmark_queries.json`; methodology in [`docs/EVALUATION.md`](docs/EVALUATION.md).

- Metrics: **NDCG@10 · MRR · Recall@10 · Precision@10**
- Baselines compared: BM25-only vs dense-only vs hybrid vs hybrid+rerank vs **Anti-Slop ranking**
- Human judgments per query: relevance · quality · originality · evidence (0–4)

```bash
make test       # cargo test --workspace + pytest + vitest
make lint       # clippy -D warnings + ruff + next lint
cargo test -p anti-slop-ranking   # focused ranking invariants
```

---

## 🗺 Roadmap

- [x] Explainable ranking engine + demo API + web UI shell
- [ ] Wire Postgres/Qdrant/Redis into live search (out of demo-mode)
- [ ] Production crawler fleet + embedding pipeline via workers
- [ ] Classifier training loop (multi-model synthetic data, fairness audits)
- [ ] Claim extraction + corroboration graph UI
- [ ] Learning-to-rank (LambdaMART) on explicit feedback, not raw clicks

---

## 🤝 Contributing

- Rust: `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test --workspace` · Python: `ruff check`, `pytest` · Web: `pnpm lint`, `pnpm test`
- No `.unwrap()` in production paths — typed errors with context.
- Every feature ships with **implementation + tests + docs**.
- Ranking changes must extend the invariant tests in `crates/ranking/src/lib.rs`.

See [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`AGENTS.md`](AGENTS.md).

---

<div align="center">

**Google + Kagi + Scholar + Hacker News + a provenance engine — with a ranking philosophy of its own.**

MIT licensed. Built for readers who still believe the web has signal worth finding.

</div>
