CREATE EXTENSION IF NOT EXISTS "pgcrypto";

CREATE TABLE IF NOT EXISTS users (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  handle TEXT UNIQUE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS domains (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  domain TEXT UNIQUE NOT NULL,
  authority_score DOUBLE PRECISION NOT NULL DEFAULT 0.45,
  editorial_score DOUBLE PRECISION NOT NULL DEFAULT 0.45,
  primary_source_score DOUBLE PRECISION NOT NULL DEFAULT 0.45,
  citation_score DOUBLE PRECISION NOT NULL DEFAULT 0.45,
  expertise_score DOUBLE PRECISION NOT NULL DEFAULT 0.45,
  originality_score DOUBLE PRECISION NOT NULL DEFAULT 0.5,
  spam_score DOUBLE PRECISION NOT NULL DEFAULT 0.2,
  historical_reliability DOUBLE PRECISION NOT NULL DEFAULT 0.5,
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS authors (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name TEXT NOT NULL,
  url TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS sources (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  kind TEXT NOT NULL,
  url TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS documents (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  url TEXT NOT NULL,
  canonical_url TEXT NOT NULL,
  domain_id UUID REFERENCES domains(id),
  domain TEXT NOT NULL DEFAULT '',
  title TEXT NOT NULL DEFAULT '',
  text TEXT NOT NULL DEFAULT '',
  language TEXT NOT NULL DEFAULT 'en',
  author TEXT,
  published_at TIMESTAMPTZ,
  modified_at TIMESTAMPTZ,
  source_type TEXT NOT NULL DEFAULT 'Unknown',
  content_hash TEXT NOT NULL DEFAULT '',
  word_count INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_documents_domain ON documents(domain);
CREATE INDEX IF NOT EXISTS idx_documents_hash ON documents(content_hash);

CREATE TABLE IF NOT EXISTS document_versions (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  document_id UUID NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
  content_hash TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS citations (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  from_doc UUID NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
  to_url TEXT NOT NULL,
  kind TEXT NOT NULL DEFAULT 'CITES',
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS document_features (
  document_id UUID PRIMARY KEY REFERENCES documents(id) ON DELETE CASCADE,
  relevance DOUBLE PRECISION NOT NULL DEFAULT 0,
  provenance DOUBLE PRECISION NOT NULL DEFAULT 0,
  information_density DOUBLE PRECISION NOT NULL DEFAULT 0,
  evidence DOUBLE PRECISION NOT NULL DEFAULT 0,
  originality DOUBLE PRECISION NOT NULL DEFAULT 0,
  expertise DOUBLE PRECISION NOT NULL DEFAULT 0,
  source_quality DOUBLE PRECISION NOT NULL DEFAULT 0,
  corroboration DOUBLE PRECISION NOT NULL DEFAULT 0,
  freshness DOUBLE PRECISION NOT NULL DEFAULT 0,
  synthetic_likelihood DOUBLE PRECISION NOT NULL DEFAULT 0.5,
  seo_manipulation DOUBLE PRECISION NOT NULL DEFAULT 0,
  ad_noise DOUBLE PRECISION NOT NULL DEFAULT 0,
  citation_density DOUBLE PRECISION NOT NULL DEFAULT 0,
  final_score DOUBLE PRECISION NOT NULL DEFAULT 0,
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS domain_features (
  domain TEXT PRIMARY KEY,
  reputation DOUBLE PRECISION NOT NULL DEFAULT 0.45,
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS queries (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  q TEXT NOT NULL,
  mode TEXT NOT NULL DEFAULT 'balanced',
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS search_events (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  query_id UUID REFERENCES queries(id),
  took_ms INTEGER NOT NULL DEFAULT 0,
  total INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS ranking_explanations (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  query_id UUID REFERENCES queries(id),
  document_id UUID REFERENCES documents(id),
  explanation JSONB NOT NULL DEFAULT '{}',
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS feedback (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  query TEXT NOT NULL,
  document_id UUID,
  verdict TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS crawl_jobs (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  seed TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'queued',
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS crawl_runs (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  job_id UUID REFERENCES crawl_jobs(id),
  url TEXT NOT NULL,
  status INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS evaluation_queries (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  q TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS evaluation_judgments (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  query_id UUID REFERENCES evaluation_queries(id),
  document_id UUID REFERENCES documents(id),
  relevance SMALLINT NOT NULL DEFAULT 0,
  quality SMALLINT NOT NULL DEFAULT 0,
  originality SMALLINT NOT NULL DEFAULT 0,
  evidence SMALLINT NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
