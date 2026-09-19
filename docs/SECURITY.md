# Security

Crawler is an SSRF surface: URL validation, private-IP blocking, DNS-rebinding
caution, redirect limits, content/size/decompression caps, HTML sanitization,
API rate limiting, request size limits. See `crates/parser::validate_crawl_url`.
