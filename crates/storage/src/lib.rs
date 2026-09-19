use serde::{Deserialize, Serialize};

/// Qdrant payload schema (spec §64).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QdrantPayload {
    pub document_id: String,
    pub domain: String,
    pub title: String,
    pub source_type: String,
    pub language: String,
    pub published_at: Option<String>,
    pub quality_score: f64,
    pub provenance_score: f64,
    pub density_score: f64,
    pub originality_score: f64,
    pub evidence_score: f64,
    pub expertise_score: f64,
    pub synthetic_likelihood: f64,
    pub seo_noise: f64,
}

pub fn qdrant_collection_schema(collection: &str) -> serde_json::Value {
    serde_json::json!({
        "collection": collection,
        "vectors": { "size": 384, "distance": "Cosine" },
        "sparse_vectors": { "text": {} },
        "payload_schema": {
            "domain": "keyword", "source_type": "keyword", "language": "keyword",
            "quality_score": "float", "published_at": "datetime"
        }
    })
}

/// Postgres DDL is in /migrations; this validates table inventory (spec §10).
pub const REQUIRED_TABLES: &[&str] = &[
    "users",
    "queries",
    "documents",
    "document_versions",
    "domains",
    "sources",
    "authors",
    "citations",
    "document_features",
    "domain_features",
    "crawl_jobs",
    "crawl_runs",
    "search_events",
    "ranking_explanations",
    "feedback",
    "evaluation_queries",
    "evaluation_judgments",
];
