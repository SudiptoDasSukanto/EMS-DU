//! Minimal HS256 JSON Web Token (pure Rust: hmac + sha2).

use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    /// user id
    pub sub: i64,
    pub role: String,
    /// expiry, unix seconds
    pub exp: i64,
}

const HEADER: &str = r#"{"alg":"HS256","typ":"JWT"}"#;

pub fn sign(claims: &Claims, secret: &str) -> String {
    let head = B64.encode(HEADER);
    let body = B64.encode(serde_json::to_vec(claims).expect("claims serialize"));
    let signing_input = format!("{head}.{body}");
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("hmac key");
    mac.update(signing_input.as_bytes());
    let sig = B64.encode(mac.finalize().into_bytes());
    format!("{signing_input}.{sig}")
}

/// Returns the claims if the signature is valid and the token has not expired.
pub fn verify(token: &str, secret: &str) -> Option<Claims> {
    let mut parts = token.split('.');
    let (head, body, sig) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() {
        return None;
    }
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).ok()?;
    mac.update(format!("{head}.{body}").as_bytes());
    mac.verify_slice(&B64.decode(sig).ok()?).ok()?;
    let claims: Claims = serde_json::from_slice(&B64.decode(body).ok()?).ok()?;
    if claims.exp < chrono::Utc::now().timestamp() {
        return None;
    }
    Some(claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_tamper() {
        let c = Claims { sub: 7, role: "eco".into(), exp: chrono::Utc::now().timestamp() + 60 };
        let t = sign(&c, "secret");
        assert_eq!(verify(&t, "secret").unwrap().sub, 7);
        assert!(verify(&t, "other").is_none());
        let expired = sign(&Claims { exp: 1, ..c }, "secret");
        assert!(verify(&expired, "secret").is_none());
    }
}
