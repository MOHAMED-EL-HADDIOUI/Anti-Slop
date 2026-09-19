use anti_slop_config::RankingWeights;
use anti_slop_core::{clamp01, Document, QualitySignals, RankedDocument};
use anti_slop_ranking::{explain, final_score};

/// Tokenize + BM25-lite for sparse retrieval without external deps in tests.
pub fn tokenize(q: &str) -> Vec<String> {
    q.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| s.len() > 2)
        .map(|s| s.to_string())
        .collect()
}

pub fn bm25_lite(query_terms: &[String], doc_text: &str, avg_len: f64) -> f64 {
    let doc_terms = tokenize(doc_text);
    if doc_terms.is_empty() {
        return 0.0;
    }
    let dl = doc_terms.len() as f64;
    let k1 = 1.2;
    let b = 0.75;
    let mut score = 0.0;
    for q in query_terms {
        let tf = doc_terms.iter().filter(|t| *t == q).count() as f64;
        if tf == 0.0 {
            continue;
        }
        // simplified IDF=1; corpus IDF would come from storage in production
        let norm = tf * (k1 + 1.0) / (tf + k1 * (1.0 - b + b * dl / avg_len.max(50.0)));
        score += norm;
    }
    clamp01(score / (query_terms.len().max(1) as f64 * 1.5))
}

/// Reciprocal Rank Fusion over ranked id lists.
pub fn rrf(lists: &[Vec<String>], k: f64) -> Vec<(String, f64)> {
    use std::collections::HashMap;
    let mut acc: HashMap<String, f64> = HashMap::new();
    for list in lists {
        for (rank, id) in list.iter().enumerate() {
            *acc.entry(id.clone()).or_default() += 1.0 / (k + rank as f64 + 1.0);
        }
    }
    let mut v: Vec<_> = acc.into_iter().collect();
    v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    v
}

/// Grouped feature inputs for signal building (keeps fn arity lint-clean).
pub struct SignalInputs {
    pub provenance: f64,
    pub density: f64,
    pub evidence: f64,
    pub originality: f64,
    pub expertise: f64,
    pub synthetic: f64,
    pub seo: f64,
    pub ad: f64,
    pub corroboration: f64,
}

/// Build quality signals from extracted features + query relevance inputs.
pub fn build_signals(
    doc: &Document,
    query_terms: &[String],
    avg_len: f64,
    f: SignalInputs,
) -> QualitySignals {
    let text = format!("{} {}", doc.title, doc.text);
    let relevance = bm25_lite(query_terms, &text, avg_len);
    QualitySignals {
        relevance,
        provenance: f.provenance,
        information_density: f.density,
        evidence: f.evidence,
        originality: f.originality,
        expertise: f.expertise,
        source_quality: doc.source_type.quality_prior(),
        corroboration: f.corroboration,
        freshness: 0.5,
        synthetic_likelihood: f.synthetic,
        seo_manipulation: f.seo,
        ad_noise: f.ad,
        citation_density: clamp01(f.evidence),
    }
}

pub fn rank_docs(
    docs: Vec<(Document, QualitySignals)>,
    weights: &RankingWeights,
) -> Vec<RankedDocument> {
    let mut out: Vec<RankedDocument> = docs
        .into_iter()
        .map(|(doc, signals)| {
            let final_score = final_score(&signals, weights);
            let mut r = RankedDocument {
                doc,
                signals,
                final_score,
                labels: vec![],
                strengths: vec![],
                weaknesses: vec![],
            };
            explain(&mut r);
            r
        })
        .collect();
    out.sort_by(|a, b| b.final_score.partial_cmp(&a.final_score).unwrap());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use anti_slop_core::SourceType;

    #[test]
    fn rrf_prefers_consensus() {
        let r = rrf(
            &[vec!["a".into(), "b".into()], vec!["b".into(), "a".into()]],
            60.0,
        );
        assert_eq!(r.len(), 2);
    }

    #[test]
    fn rank_orders_quality_over_keyword_match() {
        let w = RankingWeights::default();
        let mut d1 = Document::new(
            "https://x/1",
            "RAG evaluation",
            "RAG evaluation methods benchmarks latency p99",
        );
        d1.source_type = SourceType::AcademicPaper;
        let mut d2 = Document::new(
            "https://x/2",
            "RAG evaluation BEST 10",
            "best best best evaluation evaluation evaluation",
        );
        d2.source_type = SourceType::ContentFarm;
        let q = tokenize("RAG evaluation");
        let s1 = build_signals(
            &d1,
            &q,
            100.0,
            SignalInputs {
                provenance: 0.9,
                density: 0.9,
                evidence: 0.9,
                originality: 0.95,
                expertise: 0.8,
                synthetic: 0.05,
                seo: 0.05,
                ad: 0.05,
                corroboration: 0.6,
            },
        );
        let s2 = build_signals(
            &d2,
            &q,
            100.0,
            SignalInputs {
                provenance: 0.2,
                density: 0.25,
                evidence: 0.15,
                originality: 0.2,
                expertise: 0.15,
                synthetic: 0.7,
                seo: 0.85,
                ad: 0.6,
                corroboration: 0.1,
            },
        );
        let ranked = rank_docs(vec![(d1, s1), (d2, s2)], &w);
        assert!(ranked[0].final_score > ranked[1].final_score);
    }
}
