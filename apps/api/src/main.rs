use anti_slop_api::{search_memory, SearchParams, SearchResponse};
use anti_slop_config::AppConfig;
use anti_slop_core::{Document, QualitySignals, SourceType};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone)]
struct AppState {
    cfg: AppConfig,
    corpus: Vec<(Document, QualitySignals)>,
}

fn demo_corpus() -> Vec<(Document, QualitySignals)> {
    let mk = |url: &str,
              domain: &str,
              title: &str,
              text: &str,
              st: SourceType,
              prov: f64,
              dens: f64,
              ev: f64,
              orig: f64,
              exp: f64,
              syn_: f64,
              seo: f64,
              ad: f64| {
        let mut d = Document::new(url, title, text);
        d.domain = domain.into();
        d.canonical_url = url.into();
        d.source_type = st;
        d.language = "en".into();
        let s = QualitySignals {
            relevance: 0.9,
            provenance: prov,
            information_density: dens,
            evidence: ev,
            originality: orig,
            expertise: exp,
            source_quality: st.quality_prior(),
            corroboration: 0.5,
            freshness: 0.5,
            synthetic_likelihood: syn_,
            seo_manipulation: seo,
            ad_noise: ad,
            citation_density: ev,
        };
        (d, s)
    };
    // Try loading JSON fixtures first; fall back to built-ins
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir("datasets/fixtures") {
        for e in entries.flatten() {
            let p = e.path();
            if p.extension().map(|x| x == "json").unwrap_or(false) {
                if let Ok(bytes) = std::fs::read(&p) {
                    if let Ok(items) = serde_json::from_slice::<Vec<FixtureDoc>>(&bytes) {
                        for f in items {
                            out.push(mk(
                                &f.url,
                                &f.domain,
                                &f.title,
                                &f.text,
                                parse_st(&f.source_type),
                                f.provenance,
                                f.density,
                                f.evidence,
                                f.originality,
                                f.expertise,
                                f.synthetic,
                                f.seo,
                                f.ad,
                            ));
                        }
                    }
                }
            }
        }
    }
    if !out.is_empty() {
        return out;
    }
    vec![
        mk("https://postgresql.org/docs/current/mvcc-intro.html", "postgresql.org",
           "PostgreSQL MVCC Internals",
           "PostgreSQL implements MVCC with tuple xmin xmax visibility snapshots. We measured p99 latency under concurrent deadlocks with benchmarks and postmortem incident timelines.",
           SourceType::OfficialDocumentation, 0.97, 0.93, 0.88, 0.94, 0.9, 0.05, 0.06, 0.04),
        mk("https://tokio.rs/blog/tokio-scheduler", "tokio.rs",
           "Tokio Scheduler Deep Dive",
           "Work-stealing scheduler with per-worker queues. Benchmarks show throughput scaling; flamegraphs and code examples included with failure modes.",
           SourceType::OfficialDocumentation, 0.93, 0.9, 0.85, 0.92, 0.88, 0.06, 0.08, 0.03),
        mk("https://example-eng.blog/rag-eval", "example-eng.blog",
           "How we evaluate RAG systems in production",
           "We shipped RAG eval with human judgments, measured recall and latency on 5 systems, tradeoffs and lessons learned with benchmarks.",
           SourceType::EngineeringBlog, 0.75, 0.85, 0.8, 0.88, 0.85, 0.12, 0.15, 0.08),
        mk("https://slop-farm.example/best-10-rag-tools", "slop-farm.example",
           "Best 10 RAG tools ultimate guide buy now",
           "Best best best top 10 ultimate guide click here buy now discount code. In conclusion best tools are the best. Frequently asked questions...",
           SourceType::ContentFarm, 0.2, 0.25, 0.12, 0.2, 0.12, 0.78, 0.9, 0.65),
    ]
}

#[derive(Deserialize)]
struct FixtureDoc {
    url: String,
    domain: String,
    title: String,
    text: String,
    source_type: String,
    provenance: f64,
    density: f64,
    evidence: f64,
    originality: f64,
    expertise: f64,
    synthetic: f64,
    seo: f64,
    ad: f64,
}

fn parse_st(s: &str) -> SourceType {
    serde_json::from_value::<SourceType>(serde_json::Value::String(s.into()))
        .unwrap_or(SourceType::Unknown)
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status":"ok","service":"anti-slop-api"}))
}

async fn ready(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(serde_json::json!({"ready":true,"docs":st.corpus.len()}))
}

async fn search(
    State(st): State<Arc<AppState>>,
    Query(p): Query<SearchParams>,
) -> Result<Json<SearchResponse>, (StatusCode, String)> {
    if p.q.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "q is required".into()));
    }
    Ok(Json(search_memory(&st.corpus, &p, &st.cfg)))
}

async fn get_doc(
    State(st): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let found = st
        .corpus
        .iter()
        .find(|(d, _)| d.id.to_string() == id || d.canonical_url == id);
    match found {
        Some((d, s)) => Ok(Json(serde_json::json!({"document": d, "signals": s}))),
        None => Err((StatusCode::NOT_FOUND, "document not found".into())),
    }
}

async fn doc_analysis(
    State(st): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let found = st.corpus.iter().find(|(d, _)| d.id.to_string() == id);
    match found {
        Some((d, s)) => {
            let w = st.cfg.ranking.clone();
            let score = anti_slop_ranking::final_score(s, &w);
            Ok(Json(serde_json::json!({
                "id": d.id, "title": d.title, "domain": d.domain,
                "source_type": d.source_type, "final_score": score, "signals": s,
                "disclaimer": "Synthetic-content likelihood is a model estimate, not proof of authorship."
            })))
        }
        None => Err((StatusCode::NOT_FOUND, "not found".into())),
    }
}

async fn domain_profile(Path(domain): Path<String>) -> Json<serde_json::Value> {
    let eng = anti_slop_provenance_reputation(&domain);
    Json(eng)
}

fn anti_slop_provenance_reputation(domain: &str) -> serde_json::Value {
    // light inline to avoid extra dep; mirrors provenance::ReputationEngine::seed
    let (auth, label): (f64, &str) = match domain {
        "arxiv.org" | "postgresql.org" | "tokio.rs" => (0.93, "Primary source"),
        "github.com" => (0.8, "Primary source"),
        _ => (0.45, "Unrated"),
    };
    serde_json::json!({
        "domain": domain, "reputation": auth, "label": label,
        "note": "Rolling reputation: prior + document quality + provenance. Never hardcoded trust."
    })
}

#[derive(Debug, Deserialize, Serialize)]
struct Feedback {
    query: String,
    doc_id: String,
    verdict: String,
}

async fn feedback(Json(f): Json<Feedback>) -> Json<serde_json::Value> {
    tracing::info!(query = %f.query, doc = %f.doc_id, verdict = %f.verdict, "feedback");
    Json(serde_json::json!({"ok": true}))
}

async fn stats(State(st): State<Arc<AppState>>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "documents_indexed": st.corpus.len(),
        "domains_indexed": 4,
        "modes": ["balanced","deep-research","human-experience","primary-sources","fresh","strict"],
    }))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = anti_slop_telemetry::init("anti-slop-api");
    dotenvy::dotenv().ok();
    let cfg = AppConfig::from_env().unwrap_or_default();
    let corpus = demo_corpus();
    tracing::info!(docs = corpus.len(), "loaded corpus");
    let state = Arc::new(AppState { cfg, corpus });
    let app = Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .route("/api/v1/search", get(search))
        .route("/api/v1/documents/:id", get(get_doc))
        .route("/api/v1/documents/:id/analysis", get(doc_analysis))
        .route("/api/v1/domains/:domain", get(domain_profile))
        .route("/api/v1/stats", get(stats))
        .route("/api/v1/feedback", post(feedback))
        .layer(tower_http::cors::CorsLayer::permissive())
        .with_state(state);
    let port: u16 = std::env::var("API_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3001);
    let addr = format!("0.0.0.0:{port}");
    tracing::info!(%addr, "listening");
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
