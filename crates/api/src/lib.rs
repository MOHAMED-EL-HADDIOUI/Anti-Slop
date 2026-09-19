use anti_slop_config::AppConfig;
use anti_slop_core::{Document, QualitySignals, RankedDocument, SourceType};
use anti_slop_ranking::final_score;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct SearchParams {
    pub q: String,
    pub page: Option<usize>,
    pub limit: Option<usize>,
    pub mode: Option<String>,
    pub source_type: Option<String>,
    pub language: Option<String>,
    pub domain: Option<String>,
    pub min_quality: Option<f64>,
    pub max_synthetic: Option<f64>,
    pub max_seo_noise: Option<f64>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SearchHit {
    pub id: String,
    pub title: String,
    pub url: String,
    pub domain: String,
    pub snippet: String,
    pub scores: ScoreView,
    pub explanation: Vec<String>,
    pub labels: Vec<String>,
    pub source_type: String,
}

#[derive(Debug, Serialize)]
pub struct ScoreView {
    pub final_score: f64,
    pub relevance: f64,
    pub provenance: f64,
    pub density: f64,
    pub evidence: f64,
    pub originality: f64,
    pub synthetic_likelihood: f64,
    pub seo_noise: f64,
}

#[derive(Debug, Serialize)]
pub struct SearchResponse {
    pub query: String,
    pub took_ms: u64,
    pub total: usize,
    pub results: Vec<SearchHit>,
}

/// In-memory demo corpus search: BM25-lite + quality rerank.
/// Production path swaps this data source for Qdrant hybrid + Postgres
/// without changing the ranking/explanation contract.
pub fn search_memory(
    corpus: &[(Document, QualitySignals)],
    params: &SearchParams,
    cfg: &AppConfig,
) -> SearchResponse {
    let t0 = std::time::Instant::now();
    let mode = params.mode.clone().unwrap_or_else(|| "balanced".into());
    let weights = cfg.for_mode(&mode);
    let qterms: Vec<String> = params
        .q
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| s.len() > 2)
        .map(|s| s.to_string())
        .collect();

    let mut scored: Vec<RankedDocument> = corpus
        .iter()
        .filter(|(d, s)| {
            if let Some(ref st) = params.source_type {
                if d.source_type.as_str().to_lowercase() != st.to_lowercase() {
                    return false;
                }
            }
            if let Some(ref lang) = params.language {
                if d.language.to_lowercase() != lang.to_lowercase() {
                    return false;
                }
            }
            if let Some(ref dom) = params.domain {
                if !d.domain.contains(dom.as_str()) {
                    return false;
                }
            }
            if let Some(mq) = params.min_quality {
                if final_score(s, &weights) < mq {
                    return false;
                }
            }
            if let Some(ms) = params.max_synthetic {
                if s.synthetic_likelihood > ms {
                    return false;
                }
            }
            if let Some(mn) = params.max_seo_noise {
                if s.seo_manipulation > mn {
                    return false;
                }
            }
            // lexical prefilter: at least one query term or empty query
            qterms.is_empty()
                || qterms.iter().any(|t| {
                    d.title.to_lowercase().contains(t) || d.text.to_lowercase().contains(t)
                })
        })
        .map(|(d, s)| {
            let mut r = RankedDocument {
                doc: d.clone(),
                signals: s.clone(),
                final_score: final_score(s, &weights),
                labels: vec![],
                strengths: vec![],
                weaknesses: vec![],
            };
            anti_slop_ranking::explain(&mut r);
            r
        })
        .collect();

    scored.sort_by(|a, b| b.final_score.partial_cmp(&a.final_score).unwrap());
    let total = scored.len();
    let limit = params.limit.unwrap_or(10).clamp(1, 50);
    let page = params.page.unwrap_or(1).max(1);
    let start = (page - 1) * limit;
    let results = scored
        .into_iter()
        .skip(start)
        .take(limit)
        .map(|r| {
            let snippet = r.doc.text.chars().take(280).collect::<String>();
            SearchHit {
                id: r.doc.id.to_string(),
                title: r.doc.title.clone(),
                url: r.doc.canonical_url.clone(),
                domain: r.doc.domain.clone(),
                snippet,
                scores: ScoreView {
                    final_score: (r.final_score * 100.0).round() / 100.0,
                    relevance: r.signals.relevance,
                    provenance: r.signals.provenance,
                    density: r.signals.information_density,
                    evidence: r.signals.evidence,
                    originality: r.signals.originality,
                    synthetic_likelihood: r.signals.synthetic_likelihood,
                    seo_noise: r.signals.seo_manipulation,
                },
                explanation: r
                    .strengths
                    .iter()
                    .chain(r.weaknesses.iter())
                    .cloned()
                    .collect(),
                labels: r.labels,
                source_type: r.doc.source_type.as_str().into(),
            }
        })
        .collect();

    SearchResponse {
        query: params.q.clone(),
        took_ms: t0.elapsed().as_millis() as u64,
        total,
        results,
    }
}

pub fn parse_source_type(s: &str) -> SourceType {
    match s.to_lowercase().as_str() {
        "academicpaper" => SourceType::AcademicPaper,
        "officialdocumentation" => SourceType::OfficialDocumentation,
        _ => SourceType::Unknown,
    }
}
