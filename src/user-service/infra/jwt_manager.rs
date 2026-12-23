use crate::{
    application::auth::{AuthResult, Identity},
    domain::{
        errors::{Error, Result},
        session::Session,
    },
    interface::{clock::Clock, jwt_manager::JwtManager},
};
use anyhow::ensure;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Access,
    Refresh,
}

#[derive(Serialize, Deserialize)]
struct Claims {
    #[serde(alias = "sub")]
    user_id: Uuid,
    #[serde(alias = "sid")]
    session_id: Uuid,
    jti: Uuid,
    exp: i64,
    kind: Kind,
}

#[derive(Clone)]
pub struct JwtConfig {
    signing: EncodingKey,
    verification: DecodingKey,
    access_ttl: Duration,
    refresh_ttl: Duration,
}

impl JwtConfig {
    pub fn new(
        secret: SecretString,
        access_ttl: std::time::Duration,
        refresh_ttl: std::time::Duration,
    ) -> anyhow::Result<Self> {
        ensure!(
            secret.expose_secret().len() >= 32,
            "JWT_SECRET must be at least 32 bytes"
        );
        ensure!(
            !access_ttl.is_zero() && access_ttl.subsec_nanos() == 0,
            "JWT_ACCESS_TTL must be a positive whole number of seconds"
        );
        ensure!(
            refresh_ttl > access_ttl
                && refresh_ttl.subsec_nanos() == 0
                && refresh_ttl.as_secs() <= 31_536_000,
            "JWT_REFRESH_TTL must be longer than JWT_ACCESS_TTL, in whole seconds and at most 365d"
        );
        let bytes = secret.expose_secret().as_bytes();
        Ok(Self {
            signing: EncodingKey::from_secret(bytes)?,
            verification: DecodingKey::from_secret(bytes)?,
            access_ttl: access_ttl.try_into()?,
            refresh_ttl: refresh_ttl.try_into()?,
        })
    }
}

#[derive(Clone)]
pub struct HmacJwtManager {
    clock: Arc<dyn Clock>,
    access_ttl: Duration,
    refresh_ttl: Duration,
    signing: EncodingKey,
    verification: DecodingKey,
}

impl HmacJwtManager {
    pub fn new(config: &JwtConfig, clock: Arc<dyn Clock>) -> Self {
        Self {
            clock,
            access_ttl: config.access_ttl,
            refresh_ttl: config.refresh_ttl,
            signing: config.signing.clone(),
            verification: config.verification.clone(),
        }
    }
}

impl JwtManager for HmacJwtManager {
    fn issue(&self, identity: Identity) -> Result<(AuthResult, Session)> {
        let now = self.clock.now();
        let expires_at = now + self.refresh_ttl;
        let access_token = self.sign(identity, Kind::Access, now + self.access_ttl)?;
        let refresh_token = self.sign(identity, Kind::Refresh, expires_at)?;
        let session = Session {
            id: identity.session_id,
            user_id: identity.user_id,
            refresh_hash: self.fingerprint(&refresh_token),
            expires_at,
        };
        Ok((
            AuthResult {
                identity,
                access_token,
                refresh_token,
                access_ttl: self.access_ttl,
                refresh_ttl: self.refresh_ttl,
            },
            session,
        ))
    }

    fn access(&self, token: &str) -> Result<Identity> {
        self.verify(token, Kind::Access)
    }

    fn refresh(&self, token: &str) -> Result<Identity> {
        self.verify(token, Kind::Refresh)
    }

    fn fingerprint(&self, token: &str) -> Vec<u8> {
        Sha256::digest(token.as_bytes()).to_vec()
    }
}

impl HmacJwtManager {
    fn sign(&self, identity: Identity, kind: Kind, expires: OffsetDateTime) -> Result<String> {
        let claims = Claims {
            user_id: identity.user_id,
            session_id: identity.session_id,
            jti: Uuid::new_v4(),
            exp: expires.unix_timestamp(),
            kind,
        };
        Ok(
            encode(&Header::new(Algorithm::HS256), &claims, &self.signing)
                .map_err(anyhow::Error::from)?,
        )
    }

    fn verify(&self, token: &str, expected: Kind) -> Result<Identity> {
        let mut validation = Validation::new(Algorithm::HS256);
        // jsonwebtoken uses wall time. Check the required exp claim against our clock below.
        validation.validate_exp = false;
        let claims = decode::<Claims>(token, &self.verification, &validation)
            .map_err(|_| Error::Unauthorized)?
            .claims;
        if claims.kind != expected || claims.exp <= self.clock.now().unix_timestamp() {
            return Err(Error::Unauthorized);
        }
        Ok(Identity {
            user_id: claims.user_id,
            session_id: claims.session_id,
        })
    }
}
