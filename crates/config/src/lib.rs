use anti_slop_core::clamp01;
use serde::{Deserialize, Serialize};

/// Ranking weights (spec §32). All configurable; defaults are starting points only.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankingWeights {
    pub relevance: f64,
    pub provenance: f64,
    pub information_density: f64,
    pub evidence: f64,
    pub originality: f64,
    pub expertise: f64,
    pub source_quality: f64,
    pub corroboration: f64,
    pub freshness: f64,
    pub synthetic_penalty: f64,
    pub seo_penalty: f64,
    pub ad_penalty: f64,
}

impl Default for RankingWeights {
    fn default() -> Self {
        Self {
            relevance: 0.30,
            provenance: 0.15,
            information_density: 0.12,
            evidence: 0.10,
            originality: 0.08,
            expertise: 0.07,
            source_quality: 0.05,
            corroboration: 0.05,
            freshness: 0.03,
            synthetic_penalty: 0.10,
            seo_penalty: 0.08,
            ad_penalty: 0.05,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CrawlerConfig {
    pub max_concurrency: usize,
    pub per_domain_concurrency: usize,
    pub request_timeout_seconds: u64,
    pub max_retries: u32,
    pub respect_robots_txt: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub database_url: String,
    pub redis_url: String,
    pub qdrant_url: String,
    pub qdrant_collection: String,
    pub ml_service_url: String,
    pub ranking: RankingWeights,
    pub crawler: CrawlerConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            database_url: "postgres://antisloop:antisloop@localhost:5432/antisloop".into(),
            redis_url: "redis://localhost:6379".into(),
            qdrant_url: "http://localhost:6333".into(),
            qdrant_collection: "documents".into(),
            ml_service_url: "http://localhost:8001".into(),
            ranking: RankingWeights::default(),
            crawler: CrawlerConfig {
                max_concurrency: 32,
                per_domain_concurrency: 2,
                request_timeout_seconds: 15,
                max_retries: 3,
                respect_robots_txt: true,
            },
        }
    }
}

impl AppConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        let mut cfg = Self::default();
        if let Ok(v) = std::env::var("DATABASE_URL") {
            cfg.database_url = v;
        }
        if let Ok(v) = std::env::var("REDIS_URL") {
            cfg.redis_url = v;
        }
        if let Ok(v) = std::env::var("QDRANT_URL") {
            cfg.qdrant_url = v;
        }
        if let Ok(v) = std::env::var("ML_SERVICE_URL") {
            cfg.ml_service_url = v;
        }
        // Optional weight overrides e.g. RANKING_RELEVANCE=0.3
        macro_rules! ov {
            ($env:expr, $field:ident) => {
                if let Ok(v) = std::env::var($env) {
                    if let Ok(f) = v.parse::<f64>() {
                        cfg.ranking.$field = clamp01(f);
                    }
                }
            };
        }
        ov!("RANKING_RELEVANCE", relevance);
        ov!("RANKING_PROVENANCE", provenance);
        ov!("RANKING_DENSITY", information_density);
        ov!("RANKING_EVIDENCE", evidence);
        ov!("RANKING_ORIGINALITY", originality);
        ov!("RANKING_EXPERTISE", expertise);
        Ok(cfg)
    }

    /// Mode presets (spec §34) adjust weights without forking the formula.
    pub fn for_mode(&self, mode: &str) -> RankingWeights {
        let mut w = self.ranking.clone();
        match mode {
            "deep-research" => {
                w.evidence = 0.16;
                w.provenance = 0.20;
                w.source_quality = 0.07;
                w.relevance = 0.24;
            }
            "human-experience" => {
                w.expertise = 0.14;
                w.corroboration = 0.08;
                w.source_quality = 0.03;
            }
            "primary-sources" => {
                w.provenance = 0.25;
                w.source_quality = 0.08;
                w.seo_penalty = 0.10;
            }
            "fresh" => {
                w.freshness = 0.15;
                w.relevance = 0.26;
            }
            "strict" => {
                w.synthetic_penalty = 0.16;
                w.seo_penalty = 0.14;
                w.ad_penalty = 0.08;
            }
            _ => {}
        }
        w
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_presets_shift_weights() {
        let cfg = AppConfig::default();
        let strict = cfg.for_mode("strict");
        assert!(strict.seo_penalty > cfg.ranking.seo_penalty);
        let fresh = cfg.for_mode("fresh");
        assert!(fresh.freshness > cfg.ranking.freshness);
    }
}
