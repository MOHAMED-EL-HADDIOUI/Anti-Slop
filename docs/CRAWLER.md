# Crawler

Respectful async crawler: robots.txt obeyed, per-domain concurrency 2, global 32,
15s timeout, 3 retries with backoff, URL canonicalization, 5MB content cap,
SSRF guard (private IP / localhost / metadata endpoints blocked).
See `crates/crawler`, `crates/parser`.
