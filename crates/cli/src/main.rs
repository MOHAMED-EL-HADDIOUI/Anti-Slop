use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "antisloop",
    about = "Anti-Slop CLI — search for signal, not sludge"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    Search {
        query: String,
    },
    Crawl {
        url: String,
    },
    Analyze {
        url: String,
    },
    Domain {
        name: String,
    },
    Index {
        #[arg(long)]
        source: Option<String>,
    },
    Seed {
        #[arg(long)]
        fixtures: String,
    },
    Evaluate,
    Benchmark {
        what: Option<String>,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let cfg = anti_slop_config::AppConfig::from_env().unwrap_or_default();
    match cli.cmd {
        Cmd::Search { query } => {
            println!("ANTI-SLOP\n\nSearching: {query}\n");
            // Demo: score built-in examples through ranking formula
            let w = cfg.ranking;
            let mk =
                |title: &str, prov: f64, dens: f64, ev: f64, orig: f64, syn_: f64, seo: f64| {
                    let s = anti_slop_core::QualitySignals {
                        relevance: 0.9,
                        provenance: prov,
                        information_density: dens,
                        evidence: ev,
                        originality: orig,
                        expertise: 0.7,
                        source_quality: 0.7,
                        corroboration: 0.5,
                        freshness: 0.5,
                        synthetic_likelihood: syn_,
                        seo_manipulation: seo,
                        ad_noise: 0.1,
                        citation_density: ev,
                    };
                    (title.to_string(), anti_slop_ranking::final_score(&s, &w))
                };
            let mut rows = [
                mk(
                    "Original research (arxiv)",
                    0.9,
                    0.88,
                    0.9,
                    0.95,
                    0.06,
                    0.05,
                ),
                mk("Engineering deep dive", 0.75, 0.85, 0.8, 0.88, 0.12, 0.15),
                mk("SEO farm: best 10 tools", 0.2, 0.25, 0.12, 0.2, 0.78, 0.9),
            ];
            rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            for (i, (t, s)) in rows.iter().enumerate() {
                println!("{:02}  {:.1}  {}", i + 1, s * 100.0, t);
            }
        }
        Cmd::Crawl { url } => {
            println!("Validating {url} ...");
            let c = anti_slop_parser::validate_crawl_url(&url)?;
            println!("OK: {c} (fetch via workers/crawling in full deploy)");
        }
        Cmd::Analyze { url } => {
            println!("Analysis for {url}: fetch + parse + features + rank (see /api/v1/documents/:id/analysis)");
        }
        Cmd::Domain { name } => {
            println!("Domain {name}: see GET /api/v1/domains/:domain");
        }
        Cmd::Index { source } => {
            println!(
                "Index source={:?}: discovery -> crawl -> parse -> dedup -> embed -> Qdrant",
                source
            );
        }
        Cmd::Seed { fixtures } => {
            println!("Seeding from {fixtures} (server loads datasets/fixtures/*.json at boot)");
        }
        Cmd::Evaluate => {
            println!("Evaluate: NDCG@10 / MRR / Recall@10 over datasets/evaluation/ (see docs/EVALUATION.md)");
        }
        Cmd::Benchmark { what } => {
            println!(
                "Benchmark {:?}: BM25 vs dense vs hybrid vs Anti-Slop ranking",
                what
            );
        }
    }
    Ok(())
}
