mod config;

use std::sync::Arc;
use anyhow::{Context, Result};
use auth_core::JwtVerifier;
use tracing::{info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use config::AppConfig;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();
    
        info!("Initializing Web API Server...");
        let config = AppConfig::from_env()?;
        
        info!("Config loaded: Issuer={}, audience={}", config.issuer, config.audience);
        let verifier = JwtVerifier::new(config.keys, config.issuer, config.audience)
                    .map_err(|e| anyhow::anyhow!("Failed to create Verifier: {}", e))?;
        
        let shared_verifier = Arc::new(verifier);
        info!("Auth system ready with {} key in memory", shared_verifier.key_count());

        info!("Server is ready to start");

        Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_parse_keys_valid_format() -> Result<()> {
        let mut temp_key = NamedTempFile::new()?;
        writeln!(temp_key, "-----BEGIN PUBLIC KEY-----\n...\n-----END PUBLIC KEY-----")?;
        let path = temp_key.path().to_str().unwrap();

        let env_val = format!("v1:{}", path);

        let mut keys = HashMap::new();
        for pair in env_val.split(",") {
            if let Some((kid, p)) = pair.split_once(':') {
                let content = std::fs::read(p.trim())?;
                keys.insert(kid.to_string(), content);
            }
        }

        assert!(keys.contains_key("v1"));

        let key_content = keys.get("v1").expect("Key v1 should exist");
        assert!(!key_content.is_empty(), "Key content should not be empty");
        
        Ok(())
    }

    #[test]
    fn test_parse_key_invalid_format() {
        let invalid_env = "v1-without-colon-path";
        let mut keys = HashMap::new();

        for pair in invalid_env.split(",") {
            if let Some((kid, p)) = pair.split_once(":") {
                let content = std::fs::read(p.trim()).ok();
                if let Some(c) = content {
                    keys.insert(kid.to_string(), c);
                }
            }
        }

        assert!(keys.is_empty(), "HashMap should be empty for invalid format");
    }
}