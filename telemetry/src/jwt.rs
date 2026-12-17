//! App tokens: JWTs (HS256) the server signs and checks with its secret, so
//! it keeps no record of them.
//!
//! Only `HS256` is accepted (never `none` or another algorithm), the
//! signature is checked in constant time, and an expired token is refused.

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Who issued the tokens.
pub const ISSUER: &str = "duel-telemetry";
/// What an app token may do: send duel logs.
pub const SCOPE_INGEST: &str = "ingest";

/// The fixed header of every token.
const HEADER: &str = r#"{"alg":"HS256","typ":"JWT"}"#;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claims {
    /// The player id (a UUID) the token was issued to.
    pub sub: String,
    pub scope: String,
    pub iss: String,
    /// Issued and expiry times, Unix seconds.
    pub iat: u64,
    pub exp: u64,
}

fn mac(secret: &[u8]) -> HmacSha256 {
    <HmacSha256 as KeyInit>::new_from_slice(secret).expect("HMAC takes a key of any length")
}

/// A signed token for `claims`.
pub fn sign(secret: &[u8], claims: &Claims) -> String {
    let body = format!(
        "{}.{}",
        B64.encode(HEADER),
        B64.encode(serde_json::to_vec(claims).expect("claims serialize"))
    );
    let mut m = mac(secret);
    m.update(body.as_bytes());
    format!("{body}.{}", B64.encode(m.finalize().into_bytes()))
}

/// The claims of a token signed with `secret` that has not expired at
/// `now`.
pub fn verify(secret: &[u8], token: &str, now: u64) -> Result<Claims, &'static str> {
    let mut parts = token.split('.');
    let (Some(h), Some(c), Some(s), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
        return Err("not a JWT");
    };
    let header: serde_json::Value =
        serde_json::from_slice(&B64.decode(h).map_err(|_| "bad header")?).map_err(|_| "bad header")?;
    if header.get("alg").and_then(|a| a.as_str()) != Some("HS256") {
        return Err("only HS256 tokens are accepted");
    }
    let sig = B64.decode(s).map_err(|_| "bad signature")?;
    let mut m = mac(secret);
    m.update(h.as_bytes());
    m.update(b".");
    m.update(c.as_bytes());
    m.verify_slice(&sig).map_err(|_| "bad signature")?;
    let claims: Claims = serde_json::from_slice(&B64.decode(c).map_err(|_| "bad claims")?).map_err(|_| "bad claims")?;
    if claims.iss != ISSUER {
        return Err("wrong issuer");
    }
    if claims.exp <= now {
        return Err("expired");
    }
    Ok(claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claims(exp: u64) -> Claims {
        Claims { sub: "p".into(), scope: SCOPE_INGEST.into(), iss: ISSUER.into(), iat: 100, exp }
    }

    #[test]
    fn signed_tokens_check_out_until_they_expire() {
        let t = sign(b"secret", &claims(200));
        assert_eq!(verify(b"secret", &t, 150), Ok(claims(200)));
        assert_eq!(verify(b"secret", &t, 200), Err("expired"));
        assert_eq!(verify(b"other", &t, 150), Err("bad signature"));
    }

    #[test]
    fn tampered_or_unsigned_tokens_are_refused() {
        let t = sign(b"secret", &claims(200));
        let parts: Vec<&str> = t.split('.').collect();
        // Someone else's player id, same signature.
        let other = Claims { sub: "q".into(), ..claims(200) };
        let forged = format!("{}.{}.{}", parts[0], B64.encode(serde_json::to_vec(&other).unwrap()), parts[2]);
        assert_eq!(verify(b"secret", &forged, 150), Err("bad signature"));
        // "alg": "none" with no signature.
        let none = format!("{}.{}.", B64.encode(r#"{"alg":"none"}"#), parts[1]);
        assert_eq!(verify(b"secret", &none, 150), Err("only HS256 tokens are accepted"));
        assert_eq!(verify(b"secret", "a.b", 150), Err("not a JWT"));
        assert_eq!(verify(b"secret", &format!("{t}.x"), 150), Err("not a JWT"));
    }
}
