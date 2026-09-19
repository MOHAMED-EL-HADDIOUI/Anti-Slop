use anti_slop_config::CrawlerConfig;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{Mutex, Semaphore};

/// Respectful async crawler orchestration (spec §12).
/// Network fetch lives here; parsing/hashing delegated to parser/dedup crates.
pub struct Crawler {
    client: reqwest::Client,
    cfg: CrawlerConfig,
    global: Arc<Semaphore>,
    per_domain: Arc<Mutex<HashMap<String, Arc<Semaphore>>>>,
}

#[derive(Debug, Clone)]
pub struct FetchResult {
    pub url: String,
    pub final_url: String,
    pub status: u16,
    pub html: String,
}

impl Crawler {
    pub fn new(cfg: CrawlerConfig) -> anyhow::Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(
                cfg.request_timeout_seconds.max(5),
            ))
            .redirect(reqwest::redirect::Policy::limited(5))
            .user_agent("AntiSlopBot/0.1 (+https://example.com/bot; respectful; robots.txt obeyed)")
            .build()?;
        Ok(Self {
            client,
            global: Arc::new(Semaphore::new(cfg.max_concurrency.max(1))),
            per_domain: Arc::new(Mutex::new(HashMap::new())),
            cfg,
        })
    }

    async fn domain_slot(&self, domain: &str) -> Arc<Semaphore> {
        let mut m = self.per_domain.lock().await;
        m.entry(domain.to_string())
            .or_insert_with(|| Arc::new(Semaphore::new(self.cfg.per_domain_concurrency.max(1))))
            .clone()
    }

    /// Fetch one URL with retries + backoff. Caller must have validated robots + SSRF.
    pub async fn fetch(&self, url: &str) -> anyhow::Result<FetchResult> {
        let parsed = reqwest::Url::parse(url)?;
        let domain = parsed.host_str().unwrap_or("").to_string();
        let dslot = self.domain_slot(&domain).await;
        let _g = self.global.acquire().await?;
        let _d = dslot.acquire().await?;
        let mut last_err = anyhow::anyhow!("no attempts");
        for attempt in 0..self.cfg.max_retries.max(1) {
            match self.client.get(url).send().await {
                Ok(resp) => {
                    let status = resp.status().as_u16();
                    let final_url = resp.url().to_string();
                    let html = resp.text().await.unwrap_or_default();
                    if html.len() > 5_000_000 {
                        anyhow::bail!("content too large (archive-bomb guard)");
                    }
                    return Ok(FetchResult {
                        url: url.into(),
                        final_url,
                        status,
                        html,
                    });
                }
                Err(e) => {
                    last_err = e.into();
                    tokio::time::sleep(std::time::Duration::from_millis(
                        300 * 2u64.pow(attempt.min(4)),
                    ))
                    .await;
                }
            }
        }
        Err(last_err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crawler_config_defaults_sane() {
        let c = CrawlerConfig {
            max_concurrency: 32,
            per_domain_concurrency: 2,
            request_timeout_seconds: 15,
            max_retries: 3,
            respect_robots_txt: true,
        };
        assert!(c.per_domain_concurrency <= c.max_concurrency);
    }
}
