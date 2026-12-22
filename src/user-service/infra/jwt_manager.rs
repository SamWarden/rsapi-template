use crate::{
    application::auth::{AuthResult, Identity, JwtManager},
    config::AuthConfig,
    domain::{
        errors::{Error, Result},
        session::Session,
    },
};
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
    sub: Uuid,
    sid: Uuid,
    jti: Uuid,
    exp: i64,
    kind: Kind,
}

pub struct HmacJwtManager {
    config: Arc<AuthConfig>,
    signing: EncodingKey,
    verification: DecodingKey,
}

impl HmacJwtManager {
    pub fn new(config: Arc<AuthConfig>, secret: &SecretString) -> Self {
        let bytes = secret.expose_secret().as_bytes();
        Self {
            config,
            signing: EncodingKey::from_secret(bytes),
            verification: DecodingKey::from_secret(bytes),
        }
    }

    fn sign(&self, identity: Identity, kind: Kind, expires: OffsetDateTime) -> Result<String> {
        let claims = Claims {
            sub: identity.user_id,
            sid: identity.session_id,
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
        validation.leeway = 0;
        let claims = decode::<Claims>(token, &self.verification, &validation)
            .map_err(|_| Error::Unauthorized)?
            .claims;
        if claims.kind != expected || claims.exp <= OffsetDateTime::now_utc().unix_timestamp() {
            return Err(Error::Unauthorized);
        }
        Ok(Identity {
            user_id: claims.sub,
            session_id: claims.sid,
        })
    }
}

impl JwtManager for HmacJwtManager {
    fn issue(&self, identity: Identity) -> Result<(AuthResult, Session)> {
        let now = OffsetDateTime::now_utc();
        let expires_at = now + Duration::seconds(self.config.refresh_seconds);
        let access_token = self.sign(
            identity,
            Kind::Access,
            now + Duration::seconds(self.config.access_seconds),
        )?;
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
