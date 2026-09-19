# BUILD SPECIFICATION: ANTI-SLOP
## A Provenance-Aware Search Engine for High-Signal Web Content

You are a senior staff-level software architect, search engineer, ML engineer, distributed-systems engineer, and product designer.

Build a production-quality open-source search engine called:

**Anti-Slop**

Tagline:

> Search for signal, not sludge.

Core idea:

The modern web contains an increasing amount of repetitive SEO content, content farms, low-information pages, affiliate pages, scraped material, synthetic text, duplicated summaries, and pages optimized primarily for search-engine ranking.

Anti-Slop should explore the opposite direction.

Instead of ranking pages primarily by conventional SEO relevance, rank them using:

1. Query relevance
2. Information density
3. Source provenance
4. Originality
5. Primary-source proximity
6. Editorial quality
7. Evidence density
8. Human-expertise signals
9. Domain reputation
10. Synthetic-content likelihood
11. SEO manipulation signals
12. Ad/navigation noise
13. Citation quality
14. Recency where appropriate
15. Cross-source corroboration

IMPORTANT:

Never claim that the system can definitively determine whether a human or AI wrote a page.

The system must describe this as:

**Synthetic Content Likelihood**

not:

**AI Generated = True**

The classifier is only one ranking signal.

The product must be designed around explainable ranking rather than an opaque "AI detector."

---

# 1. PRODUCT VISION

Build a search engine where users can search questions such as:

- "best explanation of Rust ownership"
- "distributed systems failure modes"
- "original research on RAG evaluation"
- "real experiences migrating from Kubernetes"
- "best papers about agent reliability"
- "how engineers actually deploy LLM agents"
- "PostgreSQL production incidents"
- "deep learning optimization techniques"

and receive results that prioritize:

- original technical writing
- research papers
- official documentation
- engineering blogs
- source material
- primary reports
- expert discussions
- high-signal forums
- detailed technical analyses
- real-world experience

instead of:

- generic SEO articles
- scraped summaries
- affiliate pages
- repetitive "10 best..." pages
- shallow AI-generated articles
- content farms
- keyword stuffing
- pages containing huge amounts of navigation/ad material and little useful information

The product should feel like:

**Google + Kagi + Google Scholar + Hacker News + a provenance engine**

but with a unique ranking philosophy.

---

# 2. CORE PRINCIPLE

Traditional search:

QUERY
↓
Keyword relevance
↓
Popularity / authority
↓
Ranking

Anti-Slop:

QUERY
↓
Candidate retrieval
↓
Semantic relevance
↓
Lexical relevance
↓
Source/provenance analysis
↓
Content quality analysis
↓
Information-density analysis
↓
Synthetic-content likelihood
↓
Originality analysis
↓
Evidence/citation analysis
↓
Domain reputation
↓
Cross-source corroboration
↓
Explainable ranking
↓
Results

---

# 3. PROJECT GOALS

The system must provide:

## Search

Users can perform:

- normal web search
- semantic search
- exact phrase search
- domain filtering
- source-type filtering
- date filtering
- language filtering
- quality filtering

## Quality-aware ranking

Every document receives a multidimensional score.

## Explainability

For every result, expose:

- why it ranked
- strengths
- weaknesses
- source type
- estimated information density
- citation density
- originality signals
- synthetic-content likelihood
- domain quality
- evidence quality

## Research mode

Allow users to search specifically for:

- academic papers
- primary sources
- engineering reports
- technical documentation
- expert discussions

## Anti-SEO mode

Aggressively demote:

- keyword stuffing
- excessive boilerplate
- templated articles
- affiliate pages
- doorway pages
- low-information pages
- content farms

## Discovery

Allow exploration of:

- related sources
- original source
- cited source
- source chain
- corroborating sources
- contradictory sources

---

# 4. MVP SCOPE

DO NOT build an internet-scale crawler in the first version.

The MVP must be realistically executable by one developer.

MVP must support:

### Search corpus

Start with:

- Common Crawl sample/index
- manually curated high-quality domains
- selected RSS feeds
- public technical sources
- academic/public sources
- Hacker News
- selected Reddit communities where permitted
- official documentation domains
- GitHub public repositories where permitted
- arXiv / Crossref metadata where appropriate

Do not attempt to crawl the entire internet.

---

# 5. MVP SEARCH FLOW

User enters:

"best techniques for evaluating RAG systems"

Pipeline:

```text
User Query
   |
   v
Query Analyzer
   |
   +--> semantic embedding
   |
   +--> lexical representation
   |
   +--> intent classification
   |
   v
Candidate Retrieval
   |
   +--> dense search
   +--> sparse/BM25 search
   +--> source-specific search
   |
   v
RRF / candidate fusion
   |
   v
Document feature extraction
   |
   +--> relevance
   +--> provenance
   +--> density
   +--> originality
   +--> citations
   +--> synthetic-content likelihood
   +--> SEO manipulation
   +--> source quality
   |
   v
Reranker
   |
   v
Anti-Slop Score
   |
   v
Top Results
```

---

# 6. REPOSITORY STRUCTURE

Use a monorepo.

```text
anti-slop/
│
├── apps/
│   ├── web/
│   │   ├── app/
│   │   ├── components/
│   │   ├── lib/
│   │   ├── styles/
│   │   └── tests/
│   │
│   ├── api/
│   │   └── ...
│   │
│   └── worker-dashboard/
│
├── crates/
│   ├── core/
│   ├── search/
│   ├── ranking/
│   ├── crawler/
│   ├── parser/
│   ├── provenance/
│   ├── features/
│   ├── dedup/
│   ├── storage/
│   ├── api/
│   ├── telemetry/
│   └── config/
│
├── services/
│   ├── ml-classifier/
│   ├── embedding-service/
│   └── summarizer/
│
├── workers/
│   ├── ingestion/
│   ├── crawling/
│   ├── feature-extraction/
│   └── indexing/
│
├── infra/
│   ├── docker/
│   ├── kubernetes/
│   ├── terraform/
│   └── observability/
│
├── datasets/
│   ├── domains/
│   ├── evaluation/
│   ├── classifier/
│   └── fixtures/
│
├── docs/
│   ├── architecture/
│   ├── ranking/
│   ├── ml/
│   ├── api/
│   └── research/
│
├── scripts/
│
├── Cargo.toml
├── Cargo.lock
├── Makefile
├── docker-compose.yml
├── README.md
├── LICENSE
└── CONTRIBUTING.md
```

---

# 7. TECHNOLOGY STACK

## Backend

Use:

- Rust
- Tokio
- Axum
- Serde
- SQLx
- reqwest
- tracing
- tracing-subscriber
- anyhow
- thiserror
- uuid
- chrono

Rust should own:

- API
- search orchestration
- crawling orchestration
- feature pipeline
- ranking engine
- deduplication
- indexing orchestration
- job processing

Do NOT move business logic into random Python scripts.

---

# 8. ML SERVICES

Use Python for ML where the ecosystem is stronger.

Use:

- Python 3.12+
- FastAPI
- PyTorch
- Hugging Face Transformers
- sentence-transformers
- scikit-learn
- pandas
- numpy

ML service responsibilities:

- embeddings
- synthetic-content likelihood model
- source/document classification
- optional summarization
- optional query classification

Keep Python isolated behind an HTTP/gRPC boundary.

Rust must not depend directly on Python internals.

---

# 9. VECTOR SEARCH

Use:

**Qdrant**

Store:

- dense embeddings
- sparse representations
- document metadata
- source metadata
- ranking features
- language
- timestamp
- document hash
- domain ID
- source type

Use hybrid retrieval:

```text
Dense retrieval
       +
Sparse lexical retrieval
       |
       v
RRF fusion
       |
       v
Candidate set
       |
       v
Quality reranking
```

Qdrant's hybrid and multi-stage search capabilities are appropriate for this architecture.

---

# 10. PRIMARY DATABASE

Use PostgreSQL.

Tables:

```text
users
queries
documents
document_versions
domains
sources
authors
citations
document_features
domain_features
crawl_jobs
crawl_runs
search_events
ranking_explanations
feedback
evaluation_queries
evaluation_judgments
```

---

# 11. OBJECT STORAGE

Use S3-compatible storage.

Local development:

MinIO

Production:

AWS S3 / Cloudflare R2 / compatible provider.

Store:

- raw HTML
- cleaned HTML
- extracted text
- snapshots
- model artifacts
- crawl metadata

---

# 12. CRAWLER

Build a respectful asynchronous crawler.

Requirements:

- robots.txt support
- rate limiting
- per-domain concurrency
- retry policy
- backoff
- timeout
- URL canonicalization
- redirect handling
- sitemap discovery
- HTML extraction
- boilerplate removal
- content hashing
- duplicate detection

Never build a crawler that ignores robots.txt or overloads domains.

Crawler configuration:

```toml
[crawler]
max_concurrency = 32
per_domain_concurrency = 2
request_timeout_seconds = 15
max_retries = 3
respect_robots_txt = true
```

---

# 13. DOCUMENT EXTRACTION

Extract:

```text
title
description
author
published_at
modified_at
language
canonical_url
domain
site_name
headings
paragraphs
links
outbound_links
internal_links
images
image_alt
code_blocks
tables
citations
references
schema.org metadata
OpenGraph metadata
```

Remove:

- navigation
- cookie banners
- repetitive menus
- ad containers
- footers
- tracking elements
- social widgets

Preserve:

- main content
- citations
- references
- code
- tables
- figures
- captions

---

# 14. DOCUMENT REPRESENTATION

Create:

```rust
struct Document {
    id: Uuid,
    url: String,
    canonical_url: String,
    domain_id: Uuid,
    title: String,
    text: String,
    language: String,
    author: Option<String>,
    published_at: Option<DateTime<Utc>>,
    modified_at: Option<DateTime<Utc>>,
    source_type: SourceType,
    content_hash: String,
    word_count: usize,
}
```

---

# 15. SOURCE TYPES

Create an explicit taxonomy.

```text
AcademicPaper
OfficialDocumentation
GovernmentSource
PrimaryResearch
EngineeringBlog
PersonalTechnicalBlog
IndustryReport
NewsArticle
ForumDiscussion
RedditDiscussion
HackerNewsDiscussion
GitHubRepository
GitHubIssue
CompanyBlog
CommercialContent
AffiliateContent
Aggregator
ContentFarm
Unknown
```

Do NOT automatically treat any source type as trustworthy.

Source type modifies ranking but does not decide ranking.

---

# 16. PROVENANCE ENGINE

Create a provenance graph.

Nodes:

```text
Document
Domain
Author
Organization
Paper
Repository
Dataset
Claim
Citation
```

Edges:

```text
CITES
DERIVED_FROM
REFERENCES
AUTHORED_BY
PUBLISHED_BY
HOSTED_BY
REPOST_OF
DUPLICATE_OF
RESPONDS_TO
CONTRADICTS
SUPPORTS
```

Example:

```text
Blog A
   |
   | cites
   v
Research Paper B
   |
   | references
   v
Dataset C
```

Use this graph to find the closest available source to original information.

A page that merely summarizes 10 other pages should not necessarily outrank the original source.

---

# 17. ORIGINALITY DETECTION

Implement duplicate / near-duplicate detection.

Signals:

- exact hash
- normalized hash
- SimHash
- MinHash
- n-gram overlap
- embedding similarity
- title similarity
- paragraph similarity

Classify:

```text
Original
Mostly Original
Partially Rewritten
Near Duplicate
Duplicate
Syndicated
```

Use near-duplicate relationships for ranking.

---

# 18. INFORMATION DENSITY

Create an information density score.

Goal:

Estimate how much useful information exists relative to total page material.

Example:

```text
content words = 1,850
navigation/ad/template words = 1,100

density = 1850 / (1850 + 1100)
```

Additional signals:

- unique facts per 1,000 words
- unique named entities
- technical terms
- code examples
- citations
- numeric evidence
- tables
- references
- domain-specific vocabulary
- semantic novelty
- repeated sentence ratio

Do not assume "longer = better."

A concise technical page can score extremely high.

---

# 19. SEO MANIPULATION FEATURES

Detect signals such as:

- repeated keyword phrases
- unnatural keyword density
- generic headings
- excessive H2/H3 structures
- "10 best..."
- repetitive introductions
- repetitive conclusions
- templated FAQ sections
- excessive internal links
- affiliate patterns
- commercial CTA density
- excessive related-article blocks
- auto-generated table of contents
- repetitive boilerplate

Create:

```text
seo_manipulation_score
```

Range:

```text
0.0 = no significant manipulation signals
1.0 = extremely strong manipulation signals
```

---

# 20. AD / CONTENT RATIO

Estimate:

```text
ad_noise_score
```

Signals:

- ad scripts
- ad containers
- affiliate widgets
- sponsored blocks
- popup triggers
- tracking code density
- content-to-chrome ratio

Do not punish legitimate publications simply because they contain advertisements.

Use it as a controlled signal.

---

# 21. SYNTHETIC CONTENT MODEL

Build a model estimating:

```text
synthetic_content_likelihood
```

Initial MVP:

Use a transformer classifier.

Possible architecture:

```text
DistilRoBERTa / DeBERTa encoder
        +
classification head
```

Train using carefully constructed datasets.

Classes can include:

```text
human_written
synthetic_likely
uncertain
```

However:

DO NOT present this as proof of authorship.

A page must never display:

"95% AI generated"

as an absolute factual claim.

Instead display:

"High synthetic-content likelihood"

and explain:

"This is a model estimate based on linguistic patterns and other signals. It is not proof of authorship."

---

# 22. CLASSIFIER DATASET

Create a reproducible dataset pipeline.

Human sources:

- historical technical articles
- documented author-written articles
- papers
- forums
- engineering blogs

Synthetic sources:

Generate controlled datasets using multiple models.

Important:

Use multiple generation models.

Do not train on outputs from only one LLM.

Include:

- GPT-style outputs
- Claude-style outputs
- open-source model outputs
- rewritten human text
- paraphrased human text
- translated text
- grammar-corrected text

This is critical for robustness.

---

# 23. MODEL EVALUATION

Evaluate:

```text
accuracy
precision
recall
F1
ROC-AUC
PR-AUC
false-positive rate
false-negative rate
cross-domain performance
cross-model generalization
language performance
```

Especially monitor:

```text
FALSE POSITIVE RATE
```

The model must not systematically punish:

- non-native English writers
- concise writers
- technical writers
- academic writers
- second-language authors
- older writing styles

---

# 24. LANGUAGE FAIRNESS

The initial MVP can prioritize:

- English
- French

Architecture must support:

- Arabic
- Spanish
- German
- Portuguese
- Dutch

Do not blindly assume an English detector works for all languages.

---

# 25. SOURCE QUALITY MODEL

Create domain profiles.

Example:

```text
DomainProfile {
    domain
    authority_score
    editorial_score
    primary_source_score
    citation_score
    expertise_score
    originality_score
    spam_score
    historical_reliability
}
```

Use rolling reputation instead of static hardcoded rankings.

---

# 26. DOMAIN REPUTATION

Start with manually curated priors.

Examples:

```text
Academic
Government
Documentation
Research organizations
Open-source foundations
Professional engineering communities
High-quality technical publishers
```

But:

Never hardcode:

"Domain X = always trustworthy"

Instead:

```text
domain_prior
+
document_quality
+
query_relevance
+
provenance
```

---

# 27. EVIDENCE DENSITY

Estimate:

```text
evidence_score
```

Signals:

- citations
- source links
- references
- official documents
- datasets
- experiments
- benchmarks
- measurements
- code
- screenshots
- reproducible examples

A document describing:

"I tested this on 5 systems and measured latency"

should score differently from:

"This is the best approach because experts agree."

---

# 28. EXPERTISE SIGNAL

Estimate whether the author demonstrates direct experience.

Signals:

- technical implementation details
- first-person experiments
- measured results
- architecture diagrams
- code
- benchmarks
- failure reports
- incident timelines
- concrete constraints
- references to actual systems

Do NOT classify expertise purely from writing style.

---

# 29. HUMAN EXPERIENCE SIGNAL

Create:

```text
experience_score
```

Signals:

- concrete experiences
- original observations
- unique examples
- implementation details
- failures
- tradeoffs
- lessons learned
- dated experiments

This should be treated as a probabilistic ranking feature, not proof of human authorship.

---

# 30. CROSS-SOURCE CORROBORATION

For important claims:

Find related documents.

Example:

```text
Document A
claims X

Document B
supports X

Document C
contradicts X

Document D
contains original study
```

Expose:

```text
Corroborated by 4 sources
Original source found
Contradictory evidence found
```

This is a major differentiator.

---

# 31. CLAIM EXTRACTION

Optional MVP+ feature.

Extract claims:

```json
{
  "claim": "Technique X reduced latency by 42%",
  "source": "...",
  "evidence": "...",
  "confidence": 0.84
}
```

Find supporting and contradicting documents.

---

# 32. FINAL RANKING FUNCTION

Implement an explicit score.

Start with:

```text
FinalScore =
    0.30 * relevance_score
  + 0.15 * provenance_score
  + 0.12 * information_density
  + 0.10 * evidence_score
  + 0.08 * originality_score
  + 0.07 * expertise_score
  + 0.05 * source_quality
  + 0.05 * corroboration_score
  + 0.03 * freshness_score
  - 0.10 * synthetic_content_likelihood
  - 0.08 * seo_manipulation_score
  - 0.05 * ad_noise_score
```

These weights are only initial defaults.

Implement all weights through configuration.

Example:

```yaml
ranking:
  relevance: 0.30
  provenance: 0.15
  information_density: 0.12
  evidence: 0.10
  originality: 0.08
  expertise: 0.07
  source_quality: 0.05
  corroboration: 0.05
  freshness: 0.03
  synthetic_penalty: 0.10
  seo_penalty: 0.08
  ad_penalty: 0.05
```

Build the ranking system so it can later be learned-to-rank.

---

# 33. LEARNING-TO-RANK FUTURE

Architecture must allow:

```text
LambdaMART
LightGBM
XGBoost
neural reranker
pairwise ranking
listwise ranking
```

Future training data:

```text
query
document
human judgment
click
dwell time
save
share
hide
report
```

Do not blindly optimize for clicks.

Clicks can reinforce sensational content.

Prioritize:

```text
successful search session
long-term satisfaction
source quality
explicit positive feedback
```

---

# 34. SEARCH MODES

Implement:

## Balanced

Normal Anti-Slop ranking.

## Deep Research

Strongly favor:

- original research
- academic sources
- evidence
- references
- primary sources

## Human Experience

Favor:

- engineering blogs
- forums
- practitioner discussions
- personal technical reports

## Primary Sources

Aggressively favor:

- official docs
- papers
- government
- original reports
- datasets
- repositories

## Fresh

Prioritize recent information.

## Strict Anti-Slop

Aggressively penalize:

- content farms
- duplicates
- high SEO manipulation
- low-density pages
- high synthetic-content likelihood

---

# 35. RESULT CARD

Each search result should contain:

```text
TITLE

domain.com
source type
date

short snippet

Anti-Slop Score: 87

Why this ranks:
✓ Primary source
✓ High information density
✓ Strong evidence
✓ Original material
✓ Low SEO manipulation

Signals:
Relevance       94
Evidence        88
Originality     91
Density         93
Provenance      97
Synthetic       Low
SEO Noise       Low

[Open]
[View analysis]
[View sources]
```

---

# 36. RESULT EXPLANATION

Click:

"Why did this rank?"

Show:

```text
Ranking explanation

Relevance
███████████████████ 94

Information Density
██████████████████ 92

Evidence
████████████████ 86

Originality
███████████████████ 91

Provenance
████████████████████ 97

Synthetic Content Likelihood
████ 18

SEO Manipulation
███ 12
```

Then explain in natural language.

Example:

> This page ranked highly because it directly answers the query, contains original implementation details, links to primary research, and has a high ratio of substantive content to page noise.

---

# 37. SEARCH RESULT LABELS

Use labels such as:

```text
Primary source
Original research
High-signal
Practitioner experience
Highly cited
Well corroborated
Technical deep dive
Official documentation
Community discussion
Near duplicate
Low information density
High SEO noise
Synthetic-content likelihood: elevated
```

Do not use:

```text
AI GENERATED
FAKE
HUMAN VERIFIED
100% HUMAN
```

unless independently verified through explicit provenance.

---

# 38. WEB UI

Use:

- Next.js
- TypeScript
- Tailwind
- shadcn/ui
- Framer Motion

Design direction:

Dark, premium, research-tool aesthetic.

Think:

```text
Kagi
+
Linear
+
Arc Search
+
developer tooling
```

Avoid generic SaaS dashboards.

---

# 39. HOMEPAGE

Large center search box.

Header:

```text
ANTI-SLOP

Search for signal, not sludge.

[ Search the web... ]
```

Below:

```text
Human expertise
Original research
Primary sources
High-information content
```

Show a live ranking explanation visualization.

---

# 40. SEARCH EXPERIENCE

Layout:

```text
--------------------------------------------------
ANTI-SLOP                  Search...
--------------------------------------------------

12,840 candidate sources

Filters

[All] [Research] [Docs] [Forums] [Engineering]

--------------------------------------------------

Result 1

PostgreSQL Internals...
postgresql.org

Anti-Slop 94
Primary source • High evidence • Original

--------------------------------------------------

Result 2

Engineering Deep Dive...
example.com

Anti-Slop 89
Practitioner experience • High density

--------------------------------------------------
```

---

# 41. SEARCH FILTERS

Implement:

```text
Source type
Date
Language
Domain
Minimum quality score
Minimum evidence score
Minimum originality
Maximum SEO noise
Maximum synthetic-content likelihood
```

---

# 42. DOMAIN PROFILE PAGE

Example:

```text
Domain

example.com

Anti-Slop reputation
91 / 100

Editorial quality
94

Originality
89

Evidence
93

Primary-source proximity
91

SEO manipulation
9

Synthetic-content likelihood
14

Documents indexed
18,240
```

Show historical trend:

```text
Quality over time
2024 ─────────────── 84
2025 ─────────────── 88
2026 ─────────────── 91
```

---

# 43. DOCUMENT ANALYSIS PAGE

When a user opens:

```text
Document Analysis

Title
Author
Domain
Published
Source type

--------------------------------

Quality breakdown

Relevance          92
Information density 94
Originality         96
Evidence            91
Provenance          88
SEO noise           7
Synthetic likelihood 12

--------------------------------

Provenance

This article cites:

Paper A
Paper B
Official documentation C

--------------------------------

Related original sources

...
```

---

# 44. SOURCE GRAPH

Create a visual graph.

Nodes:

```text
Article
Paper
Documentation
GitHub
Dataset
Forum discussion
```

Edges:

```text
cites
references
derived from
supports
contradicts
duplicate
```

Interactive graph.

Use:

- React Flow
- D3
- Canvas/WebGL where beneficial

---

# 45. SEARCH API

Implement:

```http
GET /api/v1/search?q=...
```

Parameters:

```text
q
page
limit
mode
source_type
language
domain
min_quality
max_synthetic
max_seo_noise
date_from
date_to
```

Response:

```json
{
  "query": "...",
  "took_ms": 182,
  "total": 18240,
  "results": [
    {
      "id": "...",
      "title": "...",
      "url": "...",
      "domain": "...",
      "snippet": "...",
      "scores": {
        "final": 0.91,
        "relevance": 0.95,
        "provenance": 0.93,
        "density": 0.89,
        "evidence": 0.88,
        "originality": 0.94,
        "synthetic_likelihood": 0.07
      },
      "explanation": [...]
    }
  ]
}
```

---

# 46. API ENDPOINTS

Implement:

```text
GET  /health
GET  /ready
GET  /api/v1/search
GET  /api/v1/documents/:id
GET  /api/v1/documents/:id/analysis
GET  /api/v1/documents/:id/provenance
GET  /api/v1/domains/:domain
GET  /api/v1/domains/:domain/history

POST /api/v1/feedback
POST /api/v1/search/evaluate

GET /api/v1/stats
GET /api/v1/admin/crawl/status
POST /api/v1/admin/crawl
```

---

# 47. OBSERVABILITY

Use:

- OpenTelemetry
- Prometheus
- Grafana
- structured logs
- tracing

Track:

```text
crawl latency
crawl success rate
documents/sec
embedding latency
classifier latency
Qdrant latency
ranking latency
p50
p95
p99
search success
zero-result searches
click-through
query reformulation
result satisfaction
```

---

# 48. TESTING

Target:

```text
Rust unit tests
Rust integration tests
API tests
crawler tests
parser tests
ranking tests
ML evaluation tests
frontend tests
Playwright E2E
```

Minimum:

```text
Core ranking: 90%+ test coverage
Parser: 90%+
API: 85%+
```

Create deterministic ranking fixtures.

Example:

```text
document A:
high relevance
high evidence
low noise

document B:
high relevance
low evidence
high SEO manipulation
```

Expected:

```text
A > B
```

---

# 49. SEARCH EVALUATION DATASET

Create benchmark queries such as:

```text
What causes PostgreSQL deadlocks?
Best methods for RAG evaluation
How does Tokio scheduling work?
Kubernetes control plane failure modes
Latest research on agent evaluation
Best database indexing strategies
```

For each query create human judgments:

```text
relevance 0-4
quality 0-4
originality 0-4
evidence 0-4
```

Measure:

```text
NDCG@10
MRR
Recall@10
Precision@10
```

Compare against:

```text
BM25 only
dense only
hybrid only
hybrid + reranker
Anti-Slop ranking
```

This comparison is extremely important for the project.

---

# 50. AB TESTING

Create ranking experiments.

Example:

```text
experiment A:
relevance = 0.50

experiment B:
relevance = 0.30
quality = 0.20
```

Track:

```text
successful sessions
query reformulations
long clicks
saves
negative feedback
```

---

# 51. ANTI-BIAS SAFEGUARDS

The ranking engine must explicitly avoid assuming:

```text
human = good
AI = bad
long = good
short = bad
popular = good
unknown = bad
academic = always true
forum = always authentic
```

Instead:

Use combinations of independent evidence.

Example:

A high-quality AI-assisted research paper can still rank extremely high.

A human-written article with no evidence and heavy SEO manipulation can rank low.

This is the correct design philosophy.

---

# 52. COLD START STRATEGY

Do not wait for billions of pages.

Seed the system with:

```text
100–500 high-quality domains
```

Then progressively expand.

Create domain categories:

```text
research
engineering
documentation
government
medicine
science
security
programming
databases
AI
systems
math
```

---

# 53. DOMAIN DISCOVERY

A domain can gain reputation from:

```text
citations
originality
expertise
user feedback
cross-source corroboration
historical document quality
```

It can lose reputation from:

```text
duplicates
content farming
SEO manipulation
spam
low information density
misleading titles
```

Use decay over time.

---

# 54. CACHING

Implement:

Redis

Cache:

```text
query embeddings
popular queries
ranking results
domain reputation
document features
LLM summaries
```

Use TTL.

---

# 55. LLM SUMMARIZATION

Do NOT run an LLM on every document.

Only summarize:

- top results
- user-requested documents
- research clusters

Pipeline:

```text
Search
↓
Top 10
↓
Retrieve important passages
↓
LLM summary
↓
Citations
```

The LLM must NEVER invent citations.

Every summary claim should point to extracted source passages.

---

# 56. RESEARCH ANSWER MODE

Optional advanced feature:

User asks:

> What are the most reliable approaches to evaluating RAG systems?

System produces:

```text
Answer

Key findings

1. ...
2. ...
3. ...

Primary evidence

[Paper]
[Benchmark]
[Engineering report]

Areas of disagreement

...

Source confidence

...

Original sources
...
```

This converts Anti-Slop from a search engine into a research tool.

---

# 57. SECURITY

Implement:

- URL validation
- SSRF protection
- private IP blocking
- DNS rebinding protection
- HTML sanitization
- content limits
- archive bombs protection
- decompression limits
- request size limits
- API authentication
- rate limiting

The crawler is a high-risk SSRF surface.

Treat external URLs as hostile input.

---

# 58. PRIVACY

Do not unnecessarily retain:

- search history
- IP addresses
- full query logs

Provide configurable retention.

An anonymous search mode should be possible.

---

# 59. COST CONTROL

The architecture must run locally.

Required local stack:

```text
PostgreSQL
Redis
Qdrant
MinIO
Rust API
Python ML service
Next.js
Prometheus
Grafana
```

Everything launched by:

```bash
docker compose up -d
```

Then:

```bash
cargo run
```

and:

```bash
pnpm dev
```

---

# 60. LOCAL DEVELOPMENT

Create:

```text
.env.example
docker-compose.yml
Makefile
justfile
README.md
```

Commands:

```bash
make dev
make test
make lint
make format
make crawl
make index
make evaluate
make benchmark
make e2e
```

---

# 61. CLI

Create:

```text
antisloop
```

CLI commands:

```bash
antisloop search "RAG evaluation"

antisloop crawl https://example.com

antisloop analyze https://example.com/article

antisloop domain analyze example.com

antisloop index --source commoncrawl

antisloop evaluate

antisloop benchmark ranking
```

CLI output:

```text
ANTI-SLOP

Searching: RAG evaluation

01  94.2  Original research
02  92.8  Engineering deep dive
03  91.4  Academic paper
04  88.7  Practitioner discussion
```

---

# 62. ADMIN DASHBOARD

Build a simple internal dashboard showing:

```text
documents indexed
domains indexed
crawl jobs
failed pages
average quality
average synthetic likelihood
top domains
top queries
zero-result queries
ranking latency
classifier performance
```

---

# 63. DATA PIPELINE

Pipeline:

```text
URL discovery
↓
crawl
↓
HTML extraction
↓
canonicalization
↓
content extraction
↓
language detection
↓
deduplication
↓
document classification
↓
feature extraction
↓
embedding
↓
index
↓
quality scoring
```

---

# 64. INDEX SCHEMA

Qdrant payload example:

```json
{
  "document_id": "...",
  "domain": "example.com",
  "title": "...",
  "source_type": "EngineeringBlog",
  "language": "en",
  "published_at": "...",
  "quality_score": 0.91,
  "provenance_score": 0.87,
  "density_score": 0.94,
  "originality_score": 0.96,
  "evidence_score": 0.89,
  "expertise_score": 0.91,
  "synthetic_likelihood": 0.11,
  "seo_noise": 0.08
}
```

---

# 65. MODULAR CRATE BOUNDARIES

Rust crates must remain independent.

```text
core
  ↓
features
  ↓
ranking
  ↓
search

crawler
  ↓
parser
  ↓
features

storage
  ↓
search

api
  ↓
search
  ↓
ranking
```

Avoid circular dependencies.

Recommended:

```text
core
    no application dependencies

config
    depends on core

parser
    depends on core

crawler
    depends on core + config

features
    depends on core

provenance
    depends on core + storage interfaces

ranking
    depends on core + features

search
    depends on ranking + storage

api
    depends on search

workers
    depend on crawler/features/search
```

Do not make:

```text
ranking -> api
crawler -> api
core -> storage
core -> qdrant
```

Core domain models must stay infrastructure-independent.

---

# 66. ERROR HANDLING

Use explicit typed errors.

Do not:

```rust
.unwrap()
```

in production paths.

Use:

```rust
thiserror
anyhow
Result<T, E>
```

with structured context.

---

# 67. PERFORMANCE TARGETS

MVP target:

```text
candidate retrieval p95 < 300ms
ranking p95 < 500ms
search API p95 < 1s
cached query p95 < 200ms
```

Crawler target:

```text
100+ documents/minute
```

Scale architecture later.

---

# 68. DESIGN SYSTEM

Create a coherent brand.

Brand:

**ANTI-SLOP**

Visual identity:

- black / off-white base
- electric signal color
- subtle green for "high signal"
- amber for uncertain
- red only for warnings
- monospace accents
- restrained motion
- technical editorial aesthetic

Avoid:

- generic purple AI gradients
- excessive glassmorphism
- generic chatbot UI
- oversized marketing cards

---

# 69. MICROINTERACTIONS

Search loading animation:

```text
Scanning signal...
Checking provenance...
Measuring density...
Comparing sources...
Ranking evidence...
```

Animated result score bars.

Hover:

```text
Why this ranked
```

Animated provenance graph.

---

# 70. RESPONSIVE UI

Must work on:

```text
desktop
laptop
tablet
mobile
```

Mobile search result must remain readable.

---

# 71. ACCESSIBILITY

Implement:

- semantic HTML
- keyboard navigation
- focus indicators
- ARIA labels
- proper contrast
- reduced motion mode

Target WCAG AA.

---

# 72. DOCUMENTATION

Write:

```text
README.md
ARCHITECTURE.md
RANKING.md
ML.md
CRAWLER.md
PROVENANCE.md
EVALUATION.md
SECURITY.md
CONTRIBUTING.md
```

Include architecture diagrams using Mermaid.

---

# 73. RESEARCH DOCUMENT

Create:

```text
docs/research/anti-slop-ranking.md
```

Explain:

- problem definition
- ranking philosophy
- signal definitions
- classifier limitations
- evaluation methodology
- false-positive risks
- bias risks
- benchmark methodology
- future research

This should read like a real technical research project, not marketing copy.

---

# 74. DEMO DATA

Create a synthetic local corpus containing:

```text
10 high-quality technical pages
10 normal pages
10 SEO-heavy pages
10 repetitive pages
10 synthetic-content examples
10 academic papers
10 primary-source documents
10 forum discussions
```

This allows the application to work immediately after installation.

---

# 75. DEMO SEARCH

Seed queries:

```text
"How does Rust ownership work?"

"Best techniques for RAG evaluation"

"PostgreSQL indexing internals"

"How do large systems handle distributed failures?"

"LLM agent reliability research"
```

---

# 76. DEMO MODE

Create:

```bash
make demo
```

This should:

1. start infrastructure
2. create database schema
3. load demo documents
4. generate embeddings
5. calculate features
6. index Qdrant
7. start API
8. start web UI

A new developer should be able to run:

```bash
git clone ...
cd anti-slop
make demo
```

and immediately see the search engine.

---

# 77. QUALITY GATES

The coding agent must NOT declare the project complete until:

```text
[ ] cargo check passes
[ ] cargo test passes
[ ] clippy passes
[ ] rustfmt passes
[ ] Python tests pass
[ ] frontend tests pass
[ ] Playwright tests pass
[ ] Docker Compose starts
[ ] database migrations work
[ ] Qdrant indexing works
[ ] demo dataset loads
[ ] search endpoint works
[ ] ranking explanation works
[ ] provenance graph works
[ ] classifier service works
[ ] documentation exists
[ ] benchmark executes
```

---

# 78. IMPLEMENTATION ORDER

Build in this order.

## Phase 1 — Foundation

Build:

- monorepo
- Rust workspace
- Next.js
- PostgreSQL
- Redis
- Qdrant
- MinIO
- Docker Compose
- configuration
- logging
- health checks

## Phase 2 — Document Pipeline

Build:

- URL ingestion
- crawler
- parser
- canonicalization
- extraction
- hashing
- deduplication

## Phase 3 — Search

Build:

- embeddings
- sparse search
- dense search
- hybrid retrieval
- candidate fusion

## Phase 4 — Quality Engine

Build:

- density
- citations
- originality
- provenance
- SEO signals
- ad/noise signals
- source classification

## Phase 5 — ML

Build:

- synthetic-content classifier
- evaluation dataset
- inference API
- confidence handling

## Phase 6 — Ranking

Implement:

- ranking formula
- reranking
- explanations
- configurable weights

## Phase 7 — UI

Build:

- homepage
- search results
- filters
- result explanations
- document page
- domain profile
- provenance graph

## Phase 8 — Evaluation

Build:

- benchmark
- NDCG
- MRR
- precision
- comparison against baseline systems

## Phase 9 — Hardening

Build:

- security
- rate limiting
- SSRF protection
- observability
- documentation
- deployment

---

# 79. MVP DEFINITION OF DONE

The MVP is successful when a user can:

1. open the website
2. search a technical question
3. receive hybrid-search results
4. see Anti-Slop scores
5. see why each result ranked
6. identify primary sources
7. see originality signals
8. see information density
9. see synthetic-content likelihood
10. inspect provenance
11. filter results
12. provide feedback

The system does NOT need internet-scale coverage.

It needs:

**credible ranking + explainability + strong architecture + reproducible evaluation.**

---

# 80. FUTURE FEATURES

After MVP:

### Personal search

User-defined ranking preferences.

Example:

```text
Prefer:
academic papers
engineering reports
primary sources

Avoid:
commercial sites
AI-generated summaries
affiliate pages
```

### Browser extension

When visiting a page:

```text
Anti-Slop Score: 87

Primary source proximity: High
Originality: High
Evidence: High
SEO noise: Low
```

### Research workspace

Users can save:

- documents
- claims
- citations
- notes
- source graphs

### Search agents

Agent can perform:

```text
search
retrieve
compare
verify
trace provenance
summarize
cite
```

### Contradiction detection

Show:

```text
3 sources support this claim
2 sources disagree
1 primary source is inconclusive
```

### Personal ranking profiles

```text
Academic
Developer
Researcher
Journalist
Security
AI Engineer
```

---

# 81. IMPORTANT PRODUCT PHILOSOPHY

Do not market Anti-Slop as:

"an AI detector."

Market it as:

> A search engine that ranks information by relevance, provenance, evidence, originality, and information density.

The synthetic-content model is only one component.

The real innovation is:

**Search ranking based on information quality and provenance rather than SEO optimization.**

---

# 82. FINAL ARCHITECTURE

```text
                         ┌─────────────────────┐
                         │      Next.js UI      │
                         └──────────┬──────────┘
                                    │
                                    v
                         ┌─────────────────────┐
                         │     Rust / Axum     │
                         │      Search API     │
                         └──────────┬──────────┘
                                    │
                  ┌─────────────────┼────────────────┐
                  │                 │                │
                  v                 v                v
              PostgreSQL          Redis           Qdrant
                  │                                  │
                  │                                  │
                  │                     ┌────────────┴──────────┐
                  │                     │ Hybrid Retrieval      │
                  │                     │ Dense + Sparse + RRF  │
                  │                     └────────────┬──────────┘
                  │                                  │
                  └───────────────┐                  v
                                  │         ┌───────────────────┐
                                  └────────>│ Ranking Engine     │
                                            └─────────┬─────────┘
                                                      │
                               ┌──────────────────────┼────────────────────┐
                               │                      │                    │
                               v                      v                    v
                       Provenance Engine      Feature Engine       Python ML
                                                                      │
                                                                      v
                                                             Synthetic Likelihood
                                                                      │
                                                                      v
                                                                Final Ranking
                                                                      │
                                                                      v
                                                               Explainable UI


                    INGESTION SIDE

       Common Crawl / RSS / Seed URLs / Sources
                        │
                        v
                  Rust Crawler
                        │
                        v
                   HTML Parser
                        │
                        v
                Content Extraction
                        │
                        v
                  Deduplication
                        │
                        v
                 Feature Pipeline
                        │
             ┌──────────┼───────────┐
             v          v           v
         Embeddings   Provenance   ML Analysis
             │          │           │
             └──────────┼───────────┘
                        v
                      Qdrant
```

---

# 83. CODING AGENT BEHAVIOR

You are not allowed to take shortcuts by creating a fake prototype that only looks complete.

Prefer:

```text
working implementation
>
mock data
>
placeholder
```

unless a dependency genuinely cannot be implemented yet.

When something must be mocked, isolate it behind an interface.

Do not hardcode search results.

Do not hardcode ranking scores.

Do not fake the classifier.

Do not fake provenance.

Do not create visual-only functionality.

Implement the actual pipeline.

Every major feature must have:

```text
implementation
+
tests
+
documentation
```

Before finishing each phase:

```text
run tests
run lint
run formatter
verify integration
update documentation
```

---

# 84. FIRST EXECUTION TASK

Start immediately.

First:

1. initialize the repository
2. create the Rust workspace
3. create crate boundaries
4. create Next.js application
5. create Docker Compose
6. configure PostgreSQL
7. configure Redis
8. configure Qdrant
9. configure MinIO
10. configure Python ML service
11. implement health endpoints
12. implement migrations
13. implement minimal document model
14. implement demo dataset
15. implement first working hybrid search
16. implement initial ranking score
17. implement result explanations
18. implement the UI
19. write tests
20. document the architecture

Do not begin with advanced features.

Get the complete vertical slice working first:

```text
query
  ↓
retrieval
  ↓
ranking
  ↓
explanation
  ↓
UI
```

Then progressively add provenance, ML, crawling, evaluation, and research capabilities.

The final result should feel like a serious open-source search/research infrastructure project rather than a hackathon demo.

Project slogan:

# ANTI-SLOP
## Search for signal, not sludge.