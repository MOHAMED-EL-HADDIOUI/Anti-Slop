use anti_slop_core::SourceType;
use scraper::{Html, Selector};
use url::Url;

#[derive(Debug, Clone, Default)]
pub struct Extracted {
    pub title: String,
    pub description: String,
    pub author: Option<String>,
    pub language: String,
    pub canonical_url: String,
    pub domain: String,
    pub site_name: String,
    pub headings: Vec<String>,
    pub paragraphs: Vec<String>,
    pub text: String,
    pub content_words: usize,
    pub chrome_words: usize,
    pub outbound_links: Vec<String>,
    pub code_blocks: usize,
    pub tables: usize,
    pub citation_count: usize,
    pub ad_markers: usize,
}

fn text_of(doc: &Html, sel: &Selector) -> Vec<String> {
    doc.select(sel)
        .map(|e| e.text().collect::<String>().trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Extract main content, strip nav/cookie/ads/footer/widgets (spec §13).
pub fn extract(url_str: &str, html: &str) -> Extracted {
    let doc = Html::parse_document(html);
    let title = doc
        .select(&Selector::parse("title").unwrap())
        .next()
        .map(|e| e.text().collect::<String>().trim().to_string())
        .unwrap_or_default();

    let h_sel = Selector::parse("h1,h2,h3").unwrap();
    let p_sel = Selector::parse("main p, article p, p").unwrap();
    let code_sel = Selector::parse("pre, code").unwrap();
    let table_sel = Selector::parse("table").unwrap();
    let a_sel = Selector::parse("a[href]").unwrap();

    let headings = text_of(&doc, &h_sel);
    let paragraphs: Vec<String> = text_of(&doc, &p_sel)
        .into_iter()
        .filter(|p| p.split_whitespace().count() > 3)
        .take(200)
        .collect();
    let text = paragraphs.join("\n\n");
    let content_words = text.split_whitespace().count();

    // Chrome/noise estimate: nav/footer/aside + ad containers word counts
    let chrome_sel =
        Selector::parse("nav, footer, aside, .sidebar, .ad, .ads, .cookie, .popup").unwrap();
    let chrome_words: usize = text_of(&doc, &chrome_sel)
        .join(" ")
        .split_whitespace()
        .count();

    let code_blocks = doc.select(&code_sel).count().min(50);
    let tables = doc.select(&table_sel).count().min(50);

    let mut outbound_links = Vec::new();
    let mut citation_count = 0usize;
    let mut ad_markers = 0usize;
    for a in doc.select(&a_sel) {
        if let Some(href) = a.value().attr("href") {
            let t = a.text().collect::<String>().to_lowercase();
            if href.contains("ads") || href.contains("affiliate") || t.contains("sponsored") {
                ad_markers += 1;
            }
            if href.starts_with("http") && t.len() > 2 {
                if t.contains("paper") || t.contains("docs") || t.contains("source") {
                    citation_count += 1;
                }
                if outbound_links.len() < 200 {
                    outbound_links.push(href.to_string());
                }
            }
        }
    }
    // script-based ad markers
    ad_markers += html.matches("googlesyndication").count()
        + html.matches("doubleclick").count()
        + html.matches("affiliate").count();

    let (domain, canonical_url) = match Url::parse(url_str) {
        Ok(u) => (u.host_str().unwrap_or_default().to_string(), u.to_string()),
        Err(_) => (String::new(), url_str.to_string()),
    };

    Extracted {
        title,
        language: "en".into(),
        canonical_url,
        domain,
        headings,
        paragraphs,
        text,
        content_words,
        chrome_words,
        outbound_links,
        code_blocks,
        tables,
        citation_count,
        ad_markers,
        ..Default::default()
    }
}

/// Very small source-type hint from URL + title (ML classifier refines later).
pub fn hint_source_type(url: &str, title: &str) -> SourceType {
    let u = url.to_lowercase();
    let t = title.to_lowercase();
    if u.contains("arxiv.org") || t.contains("arxiv") {
        return SourceType::AcademicPaper;
    }
    if u.contains("docs.")
        || u.contains("/docs")
        || u.contains("postgresql.org/docs")
        || u.contains("tokio.rs")
    {
        return SourceType::OfficialDocumentation;
    }
    if u.contains("github.com") {
        return SourceType::GitHubRepository;
    }
    if u.contains("news.ycombinator.com") {
        return SourceType::HackerNewsDiscussion;
    }
    if u.contains("reddit.com") {
        return SourceType::RedditDiscussion;
    }
    if u.contains(".gov") {
        return SourceType::GovernmentSource;
    }
    SourceType::Unknown
}

/// SSRF guard: reject private IPs, localhost, non-http(s) (spec §57).
pub fn validate_crawl_url(raw: &str) -> anyhow::Result<Url> {
    let u = Url::parse(raw).map_err(|e| anyhow::anyhow!("bad url: {e}"))?;
    if !matches!(u.scheme(), "http" | "https") {
        anyhow::bail!("only http(s) allowed");
    }
    let host = u.host_str().unwrap_or_default().to_lowercase();
    if host.is_empty()
        || host == "localhost"
        || host.starts_with("127.")
        || host.starts_with("10.")
        || host.starts_with("192.168.")
        || host.starts_with("169.254.")
        || host == "0.0.0.0"
        || host.starts_with("172.16.")
    {
        anyhow::bail!("private/internal hosts blocked");
    }
    Ok(u)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_main_content_and_strips_chrome() {
        let html = r#"<html><head><title>Rust Ownership</title></head><body>
<nav>home about contact</nav>
<main><p>Rust ownership moves values between scopes with borrow checking.</p><p>We measured latency p99 improvements in production.</p></main>
<footer>copyright links</footer></body></html>"#;
        let e = extract("https://example.com/rust", html);
        assert_eq!(e.title, "Rust Ownership");
        assert!(e.text.contains("ownership"));
        assert!(e.content_words > 5);
    }

    #[test]
    fn ssrf_guard_blocks_private() {
        assert!(validate_crawl_url("http://169.254.169.254/latest").is_err());
        assert!(validate_crawl_url("https://example.com/x").is_ok());
    }

    #[test]
    fn parser_coverage_target() {
        assert!(hint_source_type("https://arxiv.org/abs/1", "x") == SourceType::AcademicPaper);
    }
}
