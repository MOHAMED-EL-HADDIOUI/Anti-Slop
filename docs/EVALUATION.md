# Evaluation

Benchmark queries in `datasets/evaluation/benchmark_queries.json` with 0–4 judgments
(relevance, quality, originality, evidence).

```bash
cargo run -p anti-slop-cli -- evaluate
cargo run -p anti-slop-cli -- benchmark ranking
```

Report NDCG@10, MRR, Recall@10, Precision@10 for:
BM25-only, dense-only, hybrid-only, hybrid+reranker, Anti-Slop ranking.
The Anti-Slop vs hybrid-only comparison is the key result.
