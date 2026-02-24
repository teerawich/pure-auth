use std::collections::HashMap;
use std::env;
use std::sync::Arc;
use anyhow::{Context, Result};
use auth_core::JwtVerifier;
use tracing::{info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Debug)]
struct AppConfig {
    issuer: String,
    audience: String,
    keys: HashMap<String, Vec<u8>>,
}

impl AppConfig {
    fn from_env() -> Result<Self>{
        dotenvy::dotenv().ok();

        let issuer = env::var("JWT_ISSUER").context("JWT_ISSUER is missing in .env")?;
        let audience = env::var("JWT_AUDIENCE").context("JWT_AUDIENCE is missing in .env")?;
        let keys_str = env::var("JWT_KEYS").context("JWT_KEYS is missing in .env")?;

        let mut keys = HashMap::new();

        for pair in keys_str.split(",") {
            if let Some((kid, path)) = pair.split_once(':') {
                let kid = kid.trim().to_string();
                let path = path.trim();

                let pem = std::fs::read(path)
                        .with_context(|| format!("Failed to read key [{}] at path [{}]", kid, path))?;
                
                keys.insert(kid, pem);
            }
        }
        
        if keys.is_empty() {
            anyhow::bail!("No key was loaded. Check your JWT_KEYS format (kid:path)");
        }

        Ok(AppConfig{issuer, audience, keys})
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();
    
        info!("Initializing Web API Server...");
        let config = AppConfig::from_env().context("Configuration error")?;
        
        info!("Config loaded: Issuer={}, audience={}", config.issuer, config.audience);
        let verifier = JwtVerifier::new(config.keys, config.issuer, config.audience)
                    .map_err(|e| anyhow::anyhow!("Failed to create Verifier: {}", e))?;
        
        let shared_verifier = Arc::new(verifier);
        info!("Auth system ready with {} key in memory", shared_verifier.key_count());

        info!("Server is ready to start");

        Ok(())
}