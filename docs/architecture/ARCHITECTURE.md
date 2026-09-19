# Anti-Slop Architecture

```mermaid
flowchart TD
    UI[Next.js UI] --> API[Axum Search API]
    API --> PG[(PostgreSQL)]
    API --> RD[(Redis cache)]
    API --> QD[(Qdrant hybrid)]
    API --> RK[Ranking engine]
    RK --> FE[Feature engine]
    RK --> PV[Provenance engine]
    RK --> ML[Python ML service]
    SEED[Seeds / RSS / Common Crawl] --> CR[Crawler]
    CR --> PA[Parser]
    PA --> DD[Dedup]
    DD --> FE
    FE --> QD
```

Crate boundaries: `core` has no infra deps. `ranking` depends on `core+features`.
`search` depends on `ranking+storage`. `api` depends on `search`. Never the reverse.
See spec §65.
