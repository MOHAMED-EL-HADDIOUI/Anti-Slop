use anti_slop_core::clamp01;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DomainProfile {
    pub domain: String,
    pub authority: f64,
    pub editorial: f64,
    pub primary_source: f64,
    pub citation: f64,
    pub expertise: f64,
    pub originality: f64,
    pub spam: f64,
    pub reliability: f64,
}

impl DomainProfile {
    pub fn reputation(&self) -> f64 {
        clamp01(
            (self.authority
                + self.editorial
                + self.primary_source
                + self.citation
                + self.expertise
                + self.originality
                + self.reliability)
                / 7.0
                - self.spam * 0.5,
        )
    }
}

/// Rolling reputation with decay (spec §53): gains from citations/originality,
/// losses from duplicates/farming/spam.
#[derive(Debug, Default)]
pub struct ReputationEngine {
    profiles: HashMap<String, DomainProfile>,
}

impl ReputationEngine {
    pub fn seed() -> Self {
        let mut e = Self::default();
        for (d, a) in [
            ("arxiv.org", 0.95),
            ("postgresql.org", 0.95),
            ("tokio.rs", 0.9),
            ("kubernetes.io", 0.9),
            ("github.com", 0.8),
            ("news.ycombinator.com", 0.75),
        ] {
            e.profiles.insert(
                d.into(),
                DomainProfile {
                    domain: d.into(),
                    authority: a,
                    editorial: 0.8,
                    primary_source: 0.85,
                    citation: 0.8,
                    expertise: 0.8,
                    originality: 0.8,
                    spam: 0.05,
                    reliability: 0.85,
                },
            );
        }
        e
    }

    pub fn get(&self, domain: &str) -> DomainProfile {
        self.profiles.get(domain).cloned().unwrap_or(DomainProfile {
            domain: domain.into(),
            authority: 0.45,
            editorial: 0.45,
            primary_source: 0.45,
            citation: 0.45,
            expertise: 0.45,
            originality: 0.5,
            spam: 0.2,
            reliability: 0.5,
        })
    }

    /// Provenance score for a doc: domain reputation blended with doc signals.
    pub fn provenance_score(&self, domain: &str, citation_count: usize, is_original: bool) -> f64 {
        let p = self.get(domain);
        let mut s = p.reputation() * 0.6 + p.primary_source * 0.2 + p.citation * 0.2;
        s += (citation_count.min(10) as f64) * 0.008;
        if is_original {
            s += 0.03;
        }
        clamp01(s)
    }
}

/// Minimal provenance edge model (spec §16).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Citation {
    pub from_doc: String,
    pub to_url: String,
    pub kind: String, // CITES | REFERENCES | DERIVED_FROM | DUPLICATE_OF ...
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seeded_domains_outrank_unknown() {
        let e = ReputationEngine::seed();
        assert!(e.get("arxiv.org").reputation() > e.get("random-farm.xyz").reputation());
    }
}
