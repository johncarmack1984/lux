//! Apple-side crypto: identity-token verification against Apple's JWKS, and
//! the signed-JWT client secret that authenticates lux to Apple's token and
//! revocation endpoints.
//!
//! Verification here is the trust boundary for the whole sign-in path — the
//! Function URL routes and the Cognito VerifyAuthChallenge trigger both run
//! through [`AppleAuth::verify_token`], so a token that fails signature,
//! issuer, audience, or expiry never touches a user record.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use jsonwebtoken::{
    decode, decode_header, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::sync::RwLock;

const APPLE_ISSUER: &str = "https://appleid.apple.com";
const APPLE_JWKS_URL: &str = "https://appleid.apple.com/auth/keys";
const APPLE_TOKEN_URL: &str = "https://appleid.apple.com/auth/token";
const APPLE_REVOKE_URL: &str = "https://appleid.apple.com/auth/revoke";

/// How long a client secret stays valid. Apple accepts up to six months; an
/// hour keeps a secret that ever leaked short-lived.
const CLIENT_SECRET_TTL: u64 = 3600;
/// A cached client secret is signed again once less than this much of its life
/// is left, so no request to Apple carries one that expires in flight.
const CLIENT_SECRET_MARGIN: u64 = 300;

/// The Sign in with Apple key (`lux/siwa-key` in Secrets Manager): the `.p8`
/// private key minted in the developer portal plus its identifiers. Signs the
/// client-secret JWT; never leaves the Lambda.
#[derive(Debug, Deserialize)]
pub struct SiwaKey {
    pub key_id: String,
    pub team_id: String,
    pub private_key: String,
}

/// What a verified identity token asserts. `email` is present only when the
/// token carries one Apple marked verified — the only email account-linking
/// may trust.
#[derive(Debug)]
pub struct AppleIdentity {
    pub sub: String,
    pub email: Option<String>,
    /// The token's expiry (epoch seconds), so the record of a spent token can
    /// outlive it ([`crate::store::spend_apple_token`]).
    pub exp: u64,
}

/// The identity-token claims we read; signature/issuer/audience/expiry are
/// validated from the raw token by the library.
#[derive(Debug, Deserialize)]
struct AppleClaims {
    sub: String,
    /// Validated by the library; read so a spent token's record outlives it.
    exp: u64,
    #[serde(default)]
    email: Option<String>,
    /// Apple sends `true` or, on some paths, the string `"true"`.
    #[serde(default)]
    email_verified: Option<Value>,
    #[serde(default)]
    nonce: Option<String>,
}

#[derive(Deserialize)]
struct Jwks {
    keys: Vec<Jwk>,
}

#[derive(Deserialize)]
struct Jwk {
    kid: String,
    n: String,
    e: String,
}

pub struct AppleAuth {
    /// The app's bundle id — the native sheet's Apple `client_id` and audience.
    bundle_id: String,
    /// The web (browser) flow's Services ID — its `client_id`/audience — when
    /// configured. Absent leaves the web routes dark.
    services_id: Option<String>,
    http: reqwest::Client,
    /// Apple's signing keys by `kid`. Fetched lazily, replaced wholesale on a
    /// `kid` miss (Apple rotates keys); one forced refetch, then fail.
    keys: RwLock<HashMap<String, DecodingKey>>,
    /// Client secrets by (`kid`, `client_id`), each reused until it nears
    /// expiry. Signing one per request let the number of ES256 signatures
    /// follow the number of requests, which is what a timing side channel in
    /// the signer needs (RUSTSEC-2026-0387, crypto-bigint 0.5).
    secrets: Mutex<HashMap<(String, String), CachedSecret>>,
}

/// A signed client secret and the `exp` it carries.
struct CachedSecret {
    jwt: String,
    exp: u64,
}

impl AppleAuth {
    pub fn new(bundle_id: String, services_id: Option<String>) -> Self {
        Self {
            bundle_id,
            services_id,
            http: reqwest::Client::new(),
            keys: RwLock::new(HashMap::new()),
            secrets: Mutex::new(HashMap::new()),
        }
    }

    /// The native Apple `client_id` (bundle id).
    pub fn bundle_id(&self) -> &str {
        &self.bundle_id
    }

    /// The web `client_id` (Services ID), if the web flow is configured.
    pub fn services_id(&self) -> Option<&str> {
        self.services_id.as_deref()
    }

    /// Every audience a token from us may legitimately carry: the native bundle
    /// id, plus the web Services ID when configured. Both are our own
    /// `client_id`s under our team, so a token for either is ours to trust — and
    /// the CUSTOM_AUTH verify trigger accepts either, since it re-checks the
    /// Apple `sub`↔user link regardless.
    fn audiences(&self) -> Vec<&str> {
        let mut v = vec![self.bundle_id.as_str()];
        if let Some(s) = &self.services_id {
            v.push(s.as_str());
        }
        v
    }

    /// Full verification for tokens arriving with their sheet context: claims
    /// plus the nonce binding (the token's `nonce` must equal the SHA-256 of
    /// the raw nonce the client minted for this sheet run).
    pub async fn verify_identity(
        &self,
        token: &str,
        raw_nonce: &str,
    ) -> Result<AppleIdentity, String> {
        let view = self.verify_token(token).await?;
        let Some(nonce) = view.0.nonce.as_deref() else {
            return Err("token has no nonce claim".into());
        };
        if nonce != sha256_hex(raw_nonce) {
            return Err("nonce mismatch".into());
        }
        Ok(identity(view))
    }

    /// Web-flow verification: full token verification plus a *direct* nonce
    /// match. The web authorize request carries a server-chosen opaque nonce
    /// that Apple echoes verbatim — unlike the native sheet, where the client
    /// sends the SHA-256 of a raw nonce.
    pub async fn verify_identity_web(
        &self,
        token: &str,
        expected_nonce: &str,
    ) -> Result<AppleIdentity, String> {
        let view = self.verify_token(token).await?;
        match view.0.nonce.as_deref() {
            Some(n) if n == expected_nonce => Ok(identity(view)),
            Some(_) => Err("nonce mismatch".into()),
            None => Err("token has no nonce claim".into()),
        }
    }

    /// Signature/issuer/audience/expiry verification alone — the
    /// VerifyAuthChallenge trigger's variant, which has no sheet context (the
    /// nonce binding is enforced where the token enters the system; here the
    /// binding that matters is Apple `sub` ↔ Cognito user, checked by the
    /// caller against the link store).
    pub async fn verify_token(&self, token: &str) -> Result<AppleClaimsView, String> {
        let header = decode_header(token).map_err(|e| format!("bad token header: {e}"))?;
        let kid = header.kid.ok_or_else(|| "token missing kid".to_owned())?;

        if let Some(claims) = self.try_decode(token, &kid).await? {
            return Ok(claims);
        }
        // Unknown kid: Apple rotated keys (or we never fetched). Refresh once.
        self.refresh_keys().await?;
        match self.try_decode(token, &kid).await? {
            Some(claims) => Ok(claims),
            None => Err(format!("unknown apple signing key {kid}")),
        }
    }

    /// Decode against the cached key for `kid`, if present. `Ok(None)` means
    /// "no such key cached"; a present-but-failing key is a hard error.
    async fn try_decode(&self, token: &str, kid: &str) -> Result<Option<AppleClaimsView>, String> {
        let keys = self.keys.read().await;
        let Some(key) = keys.get(kid) else {
            return Ok(None);
        };
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_issuer(&[APPLE_ISSUER]);
        validation.set_audience(&self.audiences());
        let data = decode::<AppleClaims>(token, key, &validation)
            .map_err(|e| format!("invalid token: {e}"))?;
        Ok(Some(AppleClaimsView(data.claims)))
    }

    async fn refresh_keys(&self) -> Result<(), String> {
        let jwks: Jwks = self
            .http
            .get(APPLE_JWKS_URL)
            .send()
            .await
            .map_err(|e| format!("apple jwks fetch failed: {e}"))?
            .json()
            .await
            .map_err(|e| format!("apple jwks malformed: {e}"))?;
        let fresh: HashMap<String, DecodingKey> = jwks
            .keys
            .into_iter()
            .filter_map(|k| {
                DecodingKey::from_rsa_components(&k.n, &k.e)
                    .ok()
                    .map(|dk| (k.kid, dk))
            })
            .collect();
        if fresh.is_empty() {
            return Err("apple jwks contained no usable keys".into());
        }
        *self.keys.write().await = fresh;
        Ok(())
    }

    /// Exchange the native sheet's single-use authorization code for Apple's
    /// token set; returns the refresh token (the revocable credential account
    /// deletion is required to revoke). Authenticates as the bundle id.
    pub async fn exchange_code(&self, key: &SiwaKey, code: &str) -> Result<String, String> {
        self.exchange_code_as(key, code, &self.bundle_id).await
    }

    /// The web-flow variant: authenticates as the Services ID (the `client_id`
    /// the browser authorize request used), so Apple accepts the code.
    pub async fn exchange_code_web(&self, key: &SiwaKey, code: &str) -> Result<String, String> {
        let client_id = self
            .services_id
            .as_deref()
            .ok_or("web sign-in not configured")?;
        self.exchange_code_as(key, code, client_id).await
    }

    async fn exchange_code_as(
        &self,
        key: &SiwaKey,
        code: &str,
        client_id: &str,
    ) -> Result<String, String> {
        #[derive(Deserialize)]
        struct TokenResponse {
            refresh_token: Option<String>,
        }
        let secret = self.client_secret_for(key, client_id)?;
        let resp = self
            .http
            .post(APPLE_TOKEN_URL)
            .header("content-type", "application/x-www-form-urlencoded")
            .body(form_body(&[
                ("client_id", client_id),
                ("client_secret", secret.as_str()),
                ("code", code),
                ("grant_type", "authorization_code"),
            ]))
            .send()
            .await
            .map_err(|e| format!("apple token endpoint unreachable: {e}"))?;
        if !resp.status().is_success() {
            // Error bodies carry only an error code (e.g. invalid_grant) —
            // safe to log, and the single useful diagnostic.
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(format!("apple token exchange {status}: {body}"));
        }
        let tokens: TokenResponse = resp
            .json()
            .await
            .map_err(|e| format!("apple token response malformed: {e}"))?;
        tokens
            .refresh_token
            .ok_or_else(|| "apple token response had no refresh_token".into())
    }

    /// Revoke a stored Apple refresh token (account deletion's Apple-side duty).
    /// `client_id` must be the one that minted the token (recorded on the link),
    /// since Apple ties a refresh token to the `client_id` that issued it.
    pub async fn revoke(
        &self,
        key: &SiwaKey,
        refresh_token: &str,
        client_id: &str,
    ) -> Result<(), String> {
        let secret = self.client_secret_for(key, client_id)?;
        let resp = self
            .http
            .post(APPLE_REVOKE_URL)
            .header("content-type", "application/x-www-form-urlencoded")
            .body(form_body(&[
                ("client_id", client_id),
                ("client_secret", secret.as_str()),
                ("token", refresh_token),
                ("token_type_hint", "refresh_token"),
            ]))
            .send()
            .await
            .map_err(|e| format!("apple revoke endpoint unreachable: {e}"))?;
        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            return Err(format!("apple revoke {status}: {body}"));
        }
        Ok(())
    }

    /// The client secret Apple's `/auth/token` and `/auth/revoke` require: an
    /// ES256 JWT signed with the portal-minted `.p8` key, whose `sub` is the
    /// `client_id` it authenticates. Valid for [`CLIENT_SECRET_TTL`], and
    /// reused until less than [`CLIENT_SECRET_MARGIN`] of that is left.
    fn client_secret_for(&self, key: &SiwaKey, client_id: &str) -> Result<String, String> {
        self.client_secret_at(key, client_id, now_secs())
    }

    /// [`Self::client_secret_for`] as of `now` (seconds since the epoch).
    fn client_secret_at(&self, key: &SiwaKey, client_id: &str, now: u64) -> Result<String, String> {
        // Held across the signing, so concurrent requests that find the
        // entry stale sign one secret between them.
        let mut secrets = self.secrets.lock().unwrap_or_else(PoisonError::into_inner);
        let slot = (key.key_id.clone(), client_id.to_owned());
        if let Some(cached) = secrets.get(&slot) {
            if now.saturating_add(CLIENT_SECRET_MARGIN) < cached.exp {
                return Ok(cached.jwt.clone());
            }
        }
        #[derive(Serialize)]
        struct SecretClaims<'a> {
            iss: &'a str,
            iat: u64,
            exp: u64,
            aud: &'a str,
            sub: &'a str,
        }
        let mut header = Header::new(Algorithm::ES256);
        header.kid = Some(key.key_id.clone());
        let exp = now.saturating_add(CLIENT_SECRET_TTL);
        let claims = SecretClaims {
            iss: &key.team_id,
            iat: now,
            exp,
            aud: APPLE_ISSUER,
            sub: client_id,
        };
        let signer = EncodingKey::from_ec_pem(key.private_key.as_bytes())
            .map_err(|e| format!("siwa private key unusable: {e}"))?;
        let jwt = encode(&header, &claims, &signer)
            .map_err(|e| format!("client secret signing failed: {e}"))?;
        secrets.insert(
            slot,
            CachedSecret {
                jwt: jwt.clone(),
                exp,
            },
        );
        Ok(jwt)
    }

    #[cfg(test)]
    async fn seed_key(&self, kid: &str, key: DecodingKey) {
        self.keys.write().await.insert(kid.to_owned(), key);
    }
}

/// Verified claims, exposed read-only so callers can't construct one without
/// going through verification.
pub struct AppleClaimsView(AppleClaims);

impl AppleClaimsView {
    pub fn sub(&self) -> &str {
        &self.0.sub
    }

    /// The token's expiry, epoch seconds.
    pub fn exp(&self) -> u64 {
        self.0.exp
    }
}

/// What a spent identity token is recorded under: its SHA-256, so the store
/// never holds a live bearer credential.
pub fn token_fingerprint(token: &str) -> String {
    sha256_hex(token)
}

fn identity(view: AppleClaimsView) -> AppleIdentity {
    let claims = view.0;
    let verified = match &claims.email_verified {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => s == "true",
        _ => false,
    };
    AppleIdentity {
        sub: claims.sub,
        email: claims.email.filter(|_| verified),
        exp: claims.exp,
    }
}

/// `application/x-www-form-urlencoded` body (this reqwest build compiles
/// without its form support, and the values — JWTs, Apple codes — are simple).
fn form_body(pairs: &[(&str, &str)]) -> String {
    fn enc(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        for b in s.bytes() {
            match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    out.push(b as char)
                }
                _ => {
                    use std::fmt::Write;
                    let _ = write!(out, "%{b:02X}");
                }
            }
        }
        out
    }
    pairs
        .iter()
        .map(|(k, v)| format!("{}={}", enc(k), enc(v)))
        .collect::<Vec<_>>()
        .join("&")
}

fn sha256_hex(raw: &str) -> String {
    let digest = Sha256::digest(raw.as_bytes());
    digest.iter().fold(String::new(), |mut acc, b| {
        use std::fmt::Write;
        let _ = write!(acc, "{b:02x}");
        acc
    })
}

fn now_secs() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KID: &str = "apple-test-key";
    const AUDIENCE: &str = "com.johncarmack.lux";

    // The same throwaway 2048-bit RSA test keypair lux-auth's tests use.
    const PRIVATE_PEM: &[u8] = b"-----BEGIN PRIVATE KEY-----
MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQCuCAG4yH4kvTeh
MkF84jX4Q1RgR28rEbwHG0nbnVCKNtRKsD1DijWjvoXxcLPpLmCBixF6GmyHQ8j1
tSJH5T6HSke/9mgSBnfrkpykIks/LKGJ1/6ox8h9DntfHf6z5uLUvg5geYIyXeg0
6uOxQaaDSQSpOxHzT7VoGLiZCfG/+FwdLQCMOi0bRRxfBo53rBvCJTP8ZgJX3YSK
I8Xj0NLQGZTnb1amI9HIqpxMfWRhPRpAy6kgGEai1WiMdAnDHvDxWNm5vl0rGBzB
eNHhEMEsyIBTsWMs3biNGdt2rb6qDNa3HouPApuuMPLpNm7W1fvxZ7Gghrl2ehK9
SYw1PoLzAgMBAAECggEAJesxsNjif0/JGLLSCQti1gKZllbKNpipHuVHvPW0cEEN
FW78EkTBdjmThq1XTfXgailqd+/c+MYAueSrIP4mlyTMqFtghpjpNSdfQPYF7jBj
zByHbLAHE5R9thZbgkhK4S6+BDBFeYLzjuAlF2CmDtHwlYz81sZl0NYeFp5PkdOH
6nPLbD9CRPfvEB1A/QpHU/DD1/3T8/tDBO392mJKsVxzpG62r4MTr4sP+zyKqnaj
tCO7XxkQUkOwv41JXJKLnUz6SNlSW8vz76qNcRIzccHLWrLtiIW2ZiR6fhF8lFHe
7//HZXANIbdAs+Imao/S7ekWui4wypktYaa/tvnMjQKBgQDd0HFAFPXLlNKI7l4s
sFDVBJ7nqr0G6s1cC+eJbPOVOoy7e+BSCzOp5ivk6YJjJx1yK0tmV5oqxQX17OaO
5aqZOvTLRa5ck5WCl3Q+7mSxs3FpexH6l+SHVtZGLKAoOKwGekF0sJOMgFJO7HXJ
bqLJni1UJTjkbnCMJJ+Q0PFnvwKBgQDI2lB99kOudVBcNCMD5QEcX33bpaqrGFCH
JgDhkpZDVhVMNsONpCqNU7j2nNVEvjgbat/VcdAYGIF4dp90QJHpQxYonPZ/DWps
IeNHuH5syfdYBdcrNP4WgthD0xNbluJPbcji9soofQp5uqMvdMyGNH/Z0KjlnAOJ
ymJoXKVRzQKBgQDE0pX7X93vBKKAgMst6lH/gzchqF5NCgKpf6K3Tecibq68GiKl
im0QgD5IxG8/XlEBoqsoJ+mTs/ojC1BWUjK7/xWCXdVnLkoHdC7hPJY7HFgxWdRN
QYS2FvbRk/2VUxxKLydvzNNQY/klMSsfTz3Bm8rrFJBUGi9iG4k/bjgXbwKBgB+S
oeCLG6yK6Gz2DSMJlpkdMa2bZy6qDc6Q3MaYwmInYAWw/iB/0+iPZp3tnWDG/g7h
R/pHf8yp3YBQNVSS6dzfHNaZhe4G79m7ofyeNdFoFieSE3bJR7/GJbTTs1FMcJrH
yTJUVQb0UPc9rXVCSPw3uHlG4aXmVnAMjleVaK9pAoGBANxk8XLmvRZoVoNKuUGZ
f2GOeMvrbEBLrzaSDN3mGx1dxBisaYl6P6XeKsq8cO+Y5sq+D5gzm26aIxxn/e8e
DZ9X7qMu4asofS1OhFYEzHASk/xQxzHWfQ4GElRg/DxZJv2Md3RmVPKVx8N8+Vw7
p6mW1b1y0a1+HBXK3Q29CgPg
-----END PRIVATE KEY-----
";
    const PUBLIC_PEM: &[u8] = b"-----BEGIN PUBLIC KEY-----
MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEArggBuMh+JL03oTJBfOI1
+ENUYEdvKxG8BxtJ251QijbUSrA9Q4o1o76F8XCz6S5ggYsRehpsh0PI9bUiR+U+
h0pHv/ZoEgZ365KcpCJLPyyhidf+qMfIfQ57Xx3+s+bi1L4OYHmCMl3oNOrjsUGm
g0kEqTsR80+1aBi4mQnxv/hcHS0AjDotG0UcXwaOd6wbwiUz/GYCV92EiiPF49DS
0BmU529WpiPRyKqcTH1kYT0aQMupIBhGotVojHQJwx7w8VjZub5dKxgcwXjR4RDB
LMiAU7FjLN24jRnbdq2+qgzWtx6LjwKbrjDy6TZu1tX78WexoIa5dnoSvUmMNT6C
8wIDAQAB
-----END PUBLIC KEY-----
";

    // A throwaway PKCS#8 P-256 key, standing in for a portal-minted `.p8`.
    const EC_PRIVATE_PEM: &str = "-----BEGIN PRIVATE KEY-----
MIGHAgEAMBMGByqGSM49AgEGCCqGSM49AwEHBG0wawIBAQQgMgrlg56UNdAIx8Sy
PaNjgYD9H87aiu72kVM4feGqzpehRANCAAQE52G8sprGOcAIUFXU8WtoNLLD3Q80
+yf7BVFFsN+hOx/bqJD2Ums2zRu85qOnODSQ5Mchg4vs1zkk4CHviX8W
-----END PRIVATE KEY-----
";

    #[derive(Serialize)]
    struct TestClaims {
        sub: String,
        iss: String,
        aud: String,
        exp: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        nonce: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        email: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        email_verified: Option<Value>,
    }

    impl Default for TestClaims {
        fn default() -> Self {
            Self {
                sub: "001234.abcdef.5678".into(),
                iss: APPLE_ISSUER.into(),
                aud: AUDIENCE.into(),
                exp: 4_102_444_800, // 2100-01-01
                nonce: Some(sha256_hex("raw-nonce")),
                email: Some("user@example.com".into()),
                email_verified: Some(Value::Bool(true)),
            }
        }
    }

    fn sign(claims: &TestClaims) -> String {
        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some(KID.to_string());
        encode(
            &header,
            claims,
            &EncodingKey::from_rsa_pem(PRIVATE_PEM).expect("test key parses"),
        )
        .expect("test token signs")
    }

    const SERVICES_ID: &str = "com.johncarmack.lux.signin";

    async fn auth() -> AppleAuth {
        install_provider();
        seeded(AppleAuth::new(AUDIENCE.into(), None)).await
    }

    async fn auth_web() -> AppleAuth {
        install_provider();
        seeded(AppleAuth::new(AUDIENCE.into(), Some(SERVICES_ID.into()))).await
    }

    /// Prod installs aws-lc-rs in `main()` before any client exists; tests mirror
    /// it — and MUST call this *before* `AppleAuth::new`, which builds a reqwest
    /// client that panics without a process crypto provider. (This is a global
    /// one-shot; ordering across parallel tests is why it can't hide inside a
    /// helper that runs after construction.)
    fn install_provider() {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    }

    async fn seeded(auth: AppleAuth) -> AppleAuth {
        auth.seed_key(
            KID,
            DecodingKey::from_rsa_pem(PUBLIC_PEM).expect("test key parses"),
        )
        .await;
        auth
    }

    #[tokio::test]
    async fn verifies_a_valid_token_with_nonce_and_verified_email() {
        let identity = auth()
            .await
            .verify_identity(&sign(&TestClaims::default()), "raw-nonce")
            .await
            .expect("verifies");
        assert_eq!(identity.sub, "001234.abcdef.5678");
        assert_eq!(identity.email.as_deref(), Some("user@example.com"));
    }

    #[tokio::test]
    async fn accepts_apples_stringly_email_verified() {
        let claims = TestClaims {
            email_verified: Some(Value::String("true".into())),
            ..TestClaims::default()
        };
        let identity = auth()
            .await
            .verify_identity(&sign(&claims), "raw-nonce")
            .await
            .expect("verifies");
        assert_eq!(identity.email.as_deref(), Some("user@example.com"));
    }

    #[tokio::test]
    async fn withholds_an_unverified_email() {
        let claims = TestClaims {
            email_verified: Some(Value::Bool(false)),
            ..TestClaims::default()
        };
        let identity = auth()
            .await
            .verify_identity(&sign(&claims), "raw-nonce")
            .await
            .expect("verifies");
        assert!(identity.email.is_none(), "unverified email must not link");
    }

    #[tokio::test]
    async fn rejects_a_nonce_mismatch() {
        let err = auth()
            .await
            .verify_identity(&sign(&TestClaims::default()), "some-other-nonce")
            .await
            .expect_err("must reject");
        assert!(err.contains("nonce"), "got: {err}");
    }

    #[tokio::test]
    async fn rejects_a_missing_nonce() {
        let claims = TestClaims {
            nonce: None,
            ..TestClaims::default()
        };
        assert!(auth()
            .await
            .verify_identity(&sign(&claims), "raw-nonce")
            .await
            .is_err());
    }

    #[tokio::test]
    async fn rejects_a_wrong_audience() {
        let claims = TestClaims {
            aud: "com.example.other".into(),
            ..TestClaims::default()
        };
        assert!(auth().await.verify_token(&sign(&claims)).await.is_err());
    }

    #[tokio::test]
    async fn rejects_a_wrong_issuer() {
        let claims = TestClaims {
            iss: "https://evil.example".into(),
            ..TestClaims::default()
        };
        assert!(auth().await.verify_token(&sign(&claims)).await.is_err());
    }

    #[tokio::test]
    async fn rejects_an_expired_token() {
        let claims = TestClaims {
            exp: 946_684_800, // 2000-01-01
            ..TestClaims::default()
        };
        assert!(auth().await.verify_token(&sign(&claims)).await.is_err());
    }

    #[test]
    fn client_secret_is_a_signed_es256_jwt() {
        install_provider();
        let auth = AppleAuth::new(AUDIENCE.into(), None);
        let key = SiwaKey {
            key_id: "ABC123DEFG".into(),
            team_id: "T3UN6N5K6Z".into(),
            private_key: EC_PRIVATE_PEM.into(),
        };
        let secret = auth.client_secret_for(&key, AUDIENCE).expect("mints");
        assert_eq!(secret.split('.').count(), 3, "compact JWT");
        let header = decode_header(&secret).expect("header parses");
        assert_eq!(header.alg, Algorithm::ES256);
        assert_eq!(header.kid.as_deref(), Some("ABC123DEFG"));
    }

    #[test]
    fn client_secret_is_signed_once_and_reused_until_it_nears_expiry() {
        install_provider();
        let auth = AppleAuth::new(AUDIENCE.into(), None);
        let key = SiwaKey {
            key_id: "ABC123DEFG".into(),
            team_id: "T3UN6N5K6Z".into(),
            private_key: EC_PRIVATE_PEM.into(),
        };
        let start = 1_800_000_000;
        let first = auth.client_secret_at(&key, AUDIENCE, start).expect("mints");
        // Requests through the secret's life reuse it, up to the margin …
        let last_reuse = start + CLIENT_SECRET_TTL - CLIENT_SECRET_MARGIN - 1;
        for now in [start + 1, start + 600, last_reuse] {
            assert_eq!(
                auth.client_secret_at(&key, AUDIENCE, now).expect("cached"),
                first
            );
        }
        // … then one signs a new secret, which the next request reuses.
        let renewed = auth
            .client_secret_at(&key, AUDIENCE, last_reuse + 1)
            .expect("re-signs");
        assert_ne!(renewed, first);
        assert_eq!(
            auth.client_secret_at(&key, AUDIENCE, last_reuse + 2)
                .expect("cached"),
            renewed
        );
        // The web flow's client_id gets a secret of its own.
        let web = auth
            .client_secret_at(&key, SERVICES_ID, start)
            .expect("mints");
        assert_ne!(web, first);
        assert_ne!(web, renewed);
    }

    #[tokio::test]
    async fn web_flow_accepts_the_services_id_audience() {
        // A token minted for the Services ID (the browser flow) verifies when
        // the web flow is configured …
        let claims = TestClaims {
            aud: SERVICES_ID.into(),
            nonce: Some("opaque-web-nonce".into()),
            ..TestClaims::default()
        };
        let identity = auth_web()
            .await
            .verify_identity_web(&sign(&claims), "opaque-web-nonce")
            .await
            .expect("web verifies");
        assert_eq!(identity.sub, "001234.abcdef.5678");

        // … and is rejected where the web flow is unconfigured (native only).
        assert!(auth().await.verify_token(&sign(&claims)).await.is_err());
    }

    #[tokio::test]
    async fn web_nonce_is_matched_directly_not_hashed() {
        // The web nonce is echoed verbatim by Apple — a raw match, no SHA-256.
        let claims = TestClaims {
            aud: SERVICES_ID.into(),
            nonce: Some(sha256_hex("raw")), // a hash value the client did NOT expect raw
            ..TestClaims::default()
        };
        let auth = auth_web().await;
        assert!(auth
            .verify_identity_web(&sign(&claims), "raw")
            .await
            .is_err());
        assert!(auth
            .verify_identity_web(&sign(&claims), &sha256_hex("raw"))
            .await
            .is_ok());
    }

    #[tokio::test]
    async fn native_bundle_audience_still_verifies_with_web_configured() {
        // Adding the Services ID audience must not break the native path.
        let auth = auth_web().await;
        let identity = auth
            .verify_identity(&sign(&TestClaims::default()), "raw-nonce")
            .await
            .expect("native still verifies");
        assert_eq!(identity.email.as_deref(), Some("user@example.com"));
    }

    #[tokio::test]
    async fn a_verified_identity_carries_the_token_expiry() {
        let claims = TestClaims::default();
        let identity = auth()
            .await
            .verify_identity(&sign(&claims), "raw-nonce")
            .await
            .expect("verifies");
        assert_eq!(identity.exp, claims.exp);
    }

    #[test]
    fn a_spent_token_is_recorded_by_its_sha256_never_the_token() {
        let token = sign(&TestClaims::default());
        let fingerprint = token_fingerprint(&token);
        assert_eq!(fingerprint, sha256_hex(&token));
        assert_eq!(fingerprint.len(), 64);
        assert!(!token.contains(&fingerprint) && !fingerprint.contains(&token));
        let other = sign(&TestClaims {
            sub: "009999.fedcba.4321".into(),
            ..TestClaims::default()
        });
        assert_ne!(token_fingerprint(&other), fingerprint);
    }
}
