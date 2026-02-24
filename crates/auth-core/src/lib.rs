use std::collections::HashMap;
use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AuthError {
    #[error("Invalid token header format")]
    InvalidHeader,

    #[error("Missing 'kid' (Key ID) in token header")]
    MissingKid,

    #[error("Key ID not found in authorized store")]
    KeyNotFound,

    #[error("Token verification failed: {0}")]
    VerificationFailed(String)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
    pub iss: String,
    pub aud: String,
}

pub struct JwtVerifier {
    keys: HashMap<String, DecodingKey>,
    validation: Validation
}

impl JwtVerifier {
    pub fn new(
        key_map: HashMap<String, Vec<u8>>,
        issuer: String,
        audience: String,
    ) -> Result<Self, jsonwebtoken::errors::Error> {
        let mut keys = HashMap::new();

        for(kid, pem) in key_map {
            let decoding_key = DecodingKey::from_rsa_pem(&pem)?;
            keys.insert(kid, decoding_key);
        }

        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_issuer(&[issuer]);
        validation.set_audience(&[audience]);
        validation.leeway = 60;

        Ok(Self {keys, validation})
    }

    pub fn verify(
        &self, 
        token: &str
    ) -> Result<Claims,AuthError> {
        let header = decode_header(token).map_err(|_| AuthError::InvalidHeader)?;
        let kid = header.kid.ok_or(AuthError::MissingKid)?;
        let decoding_key = self.keys.get(&kid).ok_or(AuthError::KeyNotFound)?;
        let token_data = decode::<Claims>(token, decoding_key, &self.validation)
        .map_err(|e| AuthError::VerificationFailed(e.to_string()))?;

        Ok(token_data.claims)
    }

    pub fn key_count(&self) -> usize {
        self.keys.len()
    } 
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verifier_missing_kid() {
        let verifier = JwtVerifier::new(
            HashMap::new(),
            "iss".into(),
            "aud".into(),
        ).unwrap();

        let result = verifier.verify("not.a.token");

        assert!(matches!(result, Err(AuthError::InvalidHeader)));
    }
}