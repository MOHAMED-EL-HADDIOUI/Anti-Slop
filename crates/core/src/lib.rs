use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Explicit source taxonomy (spec §15). Source type modifies ranking, never decides it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "PascalCase")]
pub enum SourceType {
    AcademicPaper,
    OfficialDocumentation,
    GovernmentSource,
    PrimaryResearch,
    EngineeringBlog,
    PersonalTechnicalBlog,
    IndustryReport,
    NewsArticle,
    ForumDiscussion,
    RedditDiscussion,
    HackerNewsDiscussion,
    GitHubRepository,
    GitHubIssue,
    CompanyBlog,
    CommercialContent,
    AffiliateContent,
    Aggregator,
    ContentFarm,
    #[default]
    Unknown,
}

impl SourceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AcademicPaper => "AcademicPaper",
            Self::OfficialDocumentation => "OfficialDocumentation",
            Self::GovernmentSource => "GovernmentSource",
            Self::PrimaryResearch => "PrimaryResearch",
            Self::EngineeringBlog => "EngineeringBlog",
            Self::PersonalTechnicalBlog => "PersonalTechnicalBlog",
            Self::IndustryReport => "IndustryReport",
            Self::NewsArticle => "NewsArticle",
            Self::ForumDiscussion => "ForumDiscussion",
            Self::RedditDiscussion => "RedditDiscussion",
            Self::HackerNewsDiscussion => "HackerNewsDiscussion",
            Self::GitHubRepository => "GitHubRepository",
            Self::GitHubIssue => "GitHubIssue",
            Self::CompanyBlog => "CompanyBlog",
            Self::CommercialContent => "CommercialContent",
            Self::AffiliateContent => "AffiliateContent",
            Self::Aggregator => "Aggregator",
            Self::ContentFarm => "ContentFarm",
            Self::Unknown => "Unknown",
        }
    }

    /// Prior used as one input among many (spec §26). Never hardcoded trust.
    pub fn quality_prior(&self) -> f64 {
        match self {
            Self::AcademicPaper | Self::PrimaryResearch => 0.85,
            Self::OfficialDocumentation | Self::GovernmentSource => 0.88,
            Self::EngineeringBlog | Self::PersonalTechnicalBlog => 0.72,
            Self::GitHubRepository | Self::GitHubIssue => 0.75,
            Self::IndustryReport => 0.65,
            Self::NewsArticle => 0.55,
            Self::ForumDiscussion | Self::RedditDiscussion | Self::HackerNewsDiscussion => 0.6,
            Self::CompanyBlog => 0.5,
            Self::CommercialContent | Self::Aggregator => 0.35,
            Self::AffiliateContent | Self::ContentFarm => 0.15,
            Self::Unknown => 0.45,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: Uuid,
    pub url: String,
    pub canonical_url: String,
    pub domain: String,
    pub title: String,
    pub text: String,
    pub language: String,
    pub author: Option<String>,
    pub published_at: Option<DateTime<Utc>>,
    pub modified_at: Option<DateTime<Utc>>,
    pub source_type: SourceType,
    pub content_hash: String,
    pub word_count: usize,
}

impl Document {
    pub fn new(url: impl Into<String>, title: impl Into<String>, text: impl Into<String>) -> Self {
        let url = url.into();
        let text = text.into();
        let word_count = text.split_whitespace().count();
        Self {
            id: Uuid::new_v4(),
            canonical_url: url.clone(),
            url,
            domain: String::new(),
            title: title.into(),
            text,
            language: "en".to_string(),
            author: None,
            published_at: None,
            modified_at: None,
            source_type: SourceType::Unknown,
            content_hash: String::new(),
            word_count,
        }
    }
}

/// All 0..1 signals. Penalties are also 0..1 (0 = clean).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QualitySignals {
    pub relevance: f64,
    pub provenance: f64,
    pub information_density: f64,
    pub evidence: f64,
    pub originality: f64,
    pub expertise: f64,
    pub source_quality: f64,
    pub corroboration: f64,
    pub freshness: f64,
    pub synthetic_likelihood: f64,
    pub seo_manipulation: f64,
    pub ad_noise: f64,
    pub citation_density: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankedDocument {
    pub doc: Document,
    pub signals: QualitySignals,
    pub final_score: f64,
    pub labels: Vec<String>,
    pub strengths: Vec<String>,
    pub weaknesses: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchModePreset {
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum CoreError {
    #[error("invalid input: {0}")]
    InvalidInput(String),
}

pub fn clamp01(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_type_prior_never_trusts_fully() {
        for st in [
            SourceType::AcademicPaper,
            SourceType::OfficialDocumentation,
            SourceType::ContentFarm,
            SourceType::Unknown,
        ] {
            let p = st.quality_prior();
            assert!((0.0..=1.0).contains(&p));
            assert!(p < 1.0, "no domain is always trustworthy");
        }
    }

    #[test]
    fn clamp01_bounds() {
        assert_eq!(clamp01(-1.0), 0.0);
        assert_eq!(clamp01(2.0), 1.0);
    }
}
