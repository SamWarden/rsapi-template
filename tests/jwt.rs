use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde_json::Value;
use std::{sync::Arc, time::Duration};
use time::OffsetDateTime;
use user_service::{
    application::auth::Identity,
    infra::{
        clock::UtcClock,
        jwt_manager::{HmacJwtManager, JwtConfig},
    },
    interface::jwt_manager::JwtManager,
};
use uuid::Uuid;

#[test]
fn tokens_contain_only_identity_and_token_metadata() {
    let secret = Uuid::new_v4().to_string();
    let key = DecodingKey::from_secret(secret.as_bytes()).unwrap();
    let config = JwtConfig::new(
        secret.into(),
        Duration::from_secs(1800),
        Duration::from_secs(86400),
    )
    .unwrap();
    let jwt = HmacJwtManager::new(&config, Arc::new(UtcClock::default()));
    let identity = Identity {
        user_id: Uuid::new_v4(),
        session_id: Uuid::new_v4(),
    };
    let (tokens, _) = jwt.issue(identity).unwrap();

    for (kind, token) in [
        ("access", tokens.access_token),
        ("refresh", tokens.refresh_token),
    ] {
        let claims = decode::<Value>(&token, &key, &Validation::new(Algorithm::HS256))
            .unwrap()
            .claims;
        assert_eq!(claims["kind"], kind);
        assert!(claims["exp"].is_i64());
        assert!(Uuid::parse_str(claims["jti"].as_str().unwrap()).is_ok());
        assert_eq!(claims["user_id"], identity.user_id.to_string());
        assert_eq!(claims["session_id"], identity.session_id.to_string());
        assert_eq!(claims.as_object().unwrap().len(), 5);
    }
}

#[test]
fn tokens_expire_at_the_exact_clock_deadline() {
    let clock = Arc::new(UtcClock::default());
    let start = OffsetDateTime::UNIX_EPOCH;
    clock.set_time(start);
    let config = JwtConfig::new(
        Uuid::new_v4().to_string().into(),
        Duration::from_secs(60),
        Duration::from_secs(120),
    )
    .unwrap();
    let jwt = HmacJwtManager::new(&config, clock.clone());
    let identity = Identity {
        user_id: Uuid::new_v4(),
        session_id: Uuid::new_v4(),
    };

    let (tokens, session) = jwt.issue(identity).unwrap();

    assert_eq!(session.expires_at, start + time::Duration::minutes(2));
    clock.set_time(start + time::Duration::seconds(59));
    assert!(jwt.access(&tokens.access_token).is_ok());
    clock.set_time(start + time::Duration::seconds(60));
    assert!(jwt.access(&tokens.access_token).is_err());
    assert!(jwt.refresh(&tokens.refresh_token).is_ok());
    clock.set_time(session.expires_at);
    assert!(jwt.refresh(&tokens.refresh_token).is_err());
}
