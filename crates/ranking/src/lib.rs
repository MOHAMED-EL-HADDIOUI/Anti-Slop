use anti_slop_config::RankingWeights;
use anti_slop_core::{clamp01, QualitySignals, RankedDocument};

/// Final ranking function (spec §32). Explicit, explainable, configurable.
pub fn final_score(s: &QualitySignals, w: &RankingWeights) -> f64 {
    let positive = w.relevance * s.relevance
        + w.provenance * s.provenance
        + w.information_density * s.information_density
        + w.evidence * s.evidence
        + w.originality * s.originality
        + w.expertise * s.expertise
        + w.source_quality * s.source_quality
        + w.corroboration * s.corroboration
        + w.freshness * s.freshness;
    let penalties = w.synthetic_penalty * s.synthetic_likelihood
        + w.seo_penalty * s.seo_manipulation
        + w.ad_penalty * s.ad_noise;
    clamp01(positive - penalties + 0.05) // small prior so empty docs don't all tie at 0
}

/// Labels (spec §37). Never claims definitive AI/human authorship.
pub fn labels_for(s: &QualitySignals, source_type: &str) -> Vec<String> {
    let mut out = Vec::new();
    match source_type {
        "OfficialDocumentation" => out.push("Official documentation".into()),
        "AcademicPaper" | "PrimaryResearch" => out.push("Original research".into()),
        "EngineeringBlog" | "PersonalTechnicalBlog" => out.push("Practitioner experience".into()),
        "ForumDiscussion" | "RedditDiscussion" | "HackerNewsDiscussion" => {
            out.push("Community discussion".into())
        }
        "GitHubRepository" | "GitHubIssue" => out.push("Primary source".into()),
        _ => {}
    }
    if s.provenance > 0.8 {
        out.push("Primary source".into());
    }
    if s.evidence > 0.75 {
        out.push("High-signal".into());
    }
    if s.information_density > 0.8 && s.evidence > 0.6 {
        out.push("Technical deep dive".into());
    }
    if s.corroboration > 0.6 {
        out.push("Well corroborated".into());
    }
    if s.originality < 0.35 {
        out.push("Near duplicate".into());
    }
    if s.information_density < 0.35 {
        out.push("Low information density".into());
    }
    if s.seo_manipulation > 0.6 {
        out.push("High SEO noise".into());
    }
    if s.synthetic_likelihood > 0.65 {
        out.push("Synthetic-content likelihood: elevated".into());
    }
    out
}

pub fn explain(doc: &mut RankedDocument) {
    let s = &doc.signals;
    let mut strengths = Vec::new();
    let mut weaknesses = Vec::new();
    if s.relevance > 0.7 {
        strengths.push("Directly answers the query".into());
    }
    if s.provenance > 0.7 {
        strengths.push("Close to primary source".into());
    }
    if s.information_density > 0.7 {
        strengths.push("High ratio of substantive content".into());
    }
    if s.evidence > 0.6 {
        strengths.push("Strong evidence and references".into());
    }
    if s.originality > 0.7 {
        strengths.push("Original material".into());
    }
    if s.seo_manipulation < 0.3 {
        strengths.push("Low SEO manipulation".into());
    }
    if s.synthetic_likelihood > 0.65 {
        weaknesses.push(
            "Elevated synthetic-content likelihood (model estimate, not proof of authorship)"
                .into(),
        );
    }
    if s.seo_manipulation > 0.6 {
        weaknesses.push("Strong SEO manipulation signals".into());
    }
    if s.information_density < 0.35 {
        weaknesses.push("Low information density".into());
    }
    if s.evidence < 0.3 {
        weaknesses.push("Little verifiable evidence".into());
    }
    if s.originality < 0.35 {
        weaknesses.push("Likely derivative or duplicated".into());
    }
    doc.strengths = strengths;
    doc.weaknesses = weaknesses;
    doc.labels = labels_for(s, doc.doc.source_type.as_str());
}

#[cfg(test)]
mod tests {
    use super::*;
    use anti_slop_core::{Document, QualitySignals};

    fn high() -> QualitySignals {
        QualitySignals {
            relevance: 0.95,
            provenance: 0.9,
            information_density: 0.9,
            evidence: 0.9,
            originality: 0.9,
            expertise: 0.85,
            source_quality: 0.9,
            corroboration: 0.7,
            freshness: 0.6,
            synthetic_likelihood: 0.07,
            seo_manipulation: 0.08,
            ad_noise: 0.05,
            citation_density: 0.8,
        }
    }

    fn slop() -> QualitySignals {
        QualitySignals {
            relevance: 0.9,
            provenance: 0.2,
            information_density: 0.25,
            evidence: 0.15,
            originality: 0.2,
            expertise: 0.15,
            source_quality: 0.25,
            corroboration: 0.1,
            freshness: 0.6,
            synthetic_likelihood: 0.75,
            seo_manipulation: 0.85,
            ad_noise: 0.7,
            citation_density: 0.05,
        }
    }

    #[test]
    fn spec_fixture_a_beats_b() {
        // spec §48 deterministic fixture
        let w = RankingWeights::default();
        assert!(final_score(&high(), &w) > final_score(&slop(), &w));
    }

    #[test]
    fn high_quality_ai_assisted_paper_can_rank_high() {
        // §51: don't assume AI = bad; evidence + provenance dominate
        let mut s = high();
        s.synthetic_likelihood = 0.55;
        let w = RankingWeights::default();
        assert!(final_score(&s, &w) > 0.6);
    }

    #[test]
    fn human_seo_page_ranks_low() {
        let w = RankingWeights::default();
        assert!(final_score(&slop(), &w) < 0.5);
    }

    #[test]
    fn labels_never_claim_definitive_authorship() {
        let mut d = RankedDocument {
            doc: Document::new("https://x.test", "t", "body"),
            signals: slop(),
            final_score: 0.2,
            labels: vec![],
            strengths: vec![],
            weaknesses: vec![],
        };
        explain(&mut d);
        for l in &d.labels {
            assert!(!l.contains("AI GENERATED"));
            assert!(!l.contains("100% HUMAN"));
        }
    }
}
