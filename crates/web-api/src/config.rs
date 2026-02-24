use std::collections::HashMap;
use std::env;
use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub issuer: String,
    pub audience: String,
    pub keys: HashMap<String, Vec<u8>>,
}

impl AppConfig {
    pub fn from_env() -> Result<Self>{
        dotenvy::dotenv().ok();

        let issuer = env::var("JWT_ISSUER").context("JWT_ISSUER is missing in .env")?;
        let audience = env::var("JWT_AUDIENCE").context("JWT_AUDIENCE is missing in .env")?;
        let keys_str = env::var("JWT_KEYS").context("JWT_KEYS is missing in .env")?;

        let keys = Self::parse_keys(&keys_str)?;

        Ok(Self {issuer, audience, keys})
    }

    fn parse_keys(raw_keys: &str) -> Result<HashMap<String, Vec<u8>>> {
        let mut map = HashMap::new();
        for pair in raw_keys.split(",") {
            if let Some((kid, path)) = pair.split_once(':') {
                let content = std::fs::read(path.trim())
                        .with_context(|| format!("Failed to read key [{}] at path [{}]", kid, path))?;
                
                map.insert(kid.trim().to_string(), content);
            }
        }

        if map.is_empty() {
            anyhow::bail!("No key was loaded. Check your JWT_KEYS format (kid:path)");
        }

        Ok(map)
    }
}