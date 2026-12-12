use anyhow::Result;

fn main() -> Result<()> {
    // reqwest is built with rustls-no-provider; every client reads this default.
    // rustls 0.23.48 deprecates the ring provider; drop this allow once aws-lc darwin link passes or rustls 0.24 lands.
    #[allow(deprecated)]
    let installed = rustls::crypto::ring::default_provider().install_default();
    installed.map_err(|_| anyhow::anyhow!("a rustls crypto provider was already installed"))?;

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    patinate::cli::run()
}
