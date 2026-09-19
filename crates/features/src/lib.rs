use anti_slop_core::clamp01;
use regex::Regex;
use std::sync::OnceLock;

#[allow(dead_code)]
fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Information density: useful content vs boilerplate (spec §18).
/// Never assumes longer = better.
pub fn information_density(content_words: usize, boilerplate_words: usize) -> f64 {
    let total = content_words + boilerplate_words;
    if total == 0 {
        return 0.0;
    }
    clamp01(content_words as f64 / total as f64)
}

static SEO_PHRASES: OnceLock<Regex> = OnceLock::new();

/// SEO manipulation score 0..1 (spec §19). Heuristic, explainable.
pub fn seo_manipulation_score(title: &str, text: &str, heading_count: usize) -> f64 {
    let re = SEO_PHRASES.get_or_init(|| {
        Regex::new(
            r"(?i)(best \d+|top \d+|ultimate guide|you won't believe|click here|buy now|limited offer|free download|make money|seo|affiliate|discount code|best_|top_)",
        )
        .unwrap()
    });
    let lower = format!("{} {}", title, text).to_lowercase();
    let hits = re.find_iter(&lower).count() as f64;
    let mut score = clamp01(hits / 8.0);

    // Excessive heading structure
    if heading_count > 25 {
        score = clamp01(score + 0.25);
    } else if heading_count > 15 {
        score = clamp01(score + 0.12);
    }

    // Keyword stuffing proxy: most frequent non-stopword ratio
    let mut freq = std::collections::HashMap::new();
    for w in lower.split_whitespace().take(2000) {
        let w = w.trim_matches(|c: char| !c.is_alphanumeric());
        if w.len() < 4 || STOPWORDS.contains(&w) {
            continue;
        }
        *freq.entry(w.to_string()).or_insert(0usize) += 1;
    }
    if let Some(&max) = freq.values().max() {
        let total: usize = freq.values().sum::<usize>().max(1);
        let ratio = max as f64 / total as f64;
        if ratio > 0.08 {
            score = clamp01(score + (ratio - 0.08) * 4.0);
        }
    }

    // Templated FAQ blocks
    if lower.matches("frequently asked questions").count() > 1
        || lower.matches("in conclusion").count() > 2
    {
        score = clamp01(score + 0.15);
    }
    score
}

const STOPWORDS: &[&str] = &[
    "the", "and", "for", "with", "that", "this", "from", "have", "were", "been", "will", "which",
    "their", "there", "about", "into", "more", "than", "them", "then", "also",
];

/// Evidence density 0..1 (spec §27): citations, code, tables, numbers, benchmarks.
pub fn evidence_score(
    citation_count: usize,
    code_blocks: usize,
    tables: usize,
    numeric_facts: usize,
    word_count: usize,
) -> f64 {
    let w = word_count.max(100) as f64;
    let s = (citation_count as f64 * 3.0
        + code_blocks as f64 * 4.0
        + tables as f64 * 3.0
        + numeric_facts.min(40) as f64)
        / (w / 500.0 + 6.0);
    clamp01(s / 3.0)
}

/// Expertise / experience 0..1 (spec §28-29): implementation detail, measurements, failures.
pub fn expertise_score(text: &str, code_blocks: usize) -> f64 {
    let lower = text.to_lowercase();
    let markers = [
        "i measured",
        "we measured",
        "benchmark",
        "latency",
        "throughput",
        "p99",
        "flamegraph",
        "incident",
        "postmortem",
        "tradeoff",
        "trade-off",
        "lesson learned",
        "we shipped",
        "in production",
        "failure mode",
        "root cause",
        "experiment",
    ];
    let hits = markers.iter().filter(|m| lower.contains(**m)).count() as f64;
    clamp01(hits / 8.0 + (code_blocks.min(6) as f64) / 12.0)
}

/// Ad/chrome noise 0..1 (spec §20). Controlled signal — ads alone don't condemn.
pub fn ad_noise_score(ad_markers: usize, content_words: usize, chrome_words: usize) -> f64 {
    let ratio = if content_words + chrome_words == 0 {
        0.0
    } else {
        chrome_words as f64 / (content_words + chrome_words) as f64
    };
    clamp01(ratio * 0.7 + (ad_markers.min(20) as f64) / 40.0)
}

pub fn count_numeric_facts(text: &str) -> usize {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"\d+(\.\d+)?\s*(%|ms|s|mb|gb|req/s|qps|x\b)?").unwrap());
    re.find_iter(text).take(100).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn density_formula_matches_spec_example() {
        // spec §18 example: 1850 / (1850+1100)
        let d = information_density(1850, 1100);
        assert!((d - 0.627).abs() < 0.01);
    }

    #[test]
    fn seo_heavy_page_scores_high() {
        let t =
            "Best 10 best tools top 10 ultimate guide buy now discount code click here ".repeat(3);
        let s = seo_manipulation_score("Best 10 tools", &t, 30);
        assert!(s > 0.4, "got {s}");
    }

    #[test]
    fn concise_technical_page_can_score_high_evidence() {
        let s = evidence_score(4, 3, 1, 12, 400);
        assert!(s > 0.5, "got {s}");
    }
}
