/// Initialize structured logging + tracing. Call once from binaries.
pub fn init(service: &str) -> anyhow::Result<()> {
    let filter = std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into());
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(filter))
        .with_target(true)
        .json()
        .try_init()
        .map_err(|e| anyhow::anyhow!("tracing init failed: {e}"))?;
    tracing::info!(service = service, "telemetry initialized");
    Ok(())
}
