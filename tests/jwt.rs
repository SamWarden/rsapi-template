use envconfig::Envconfig;
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde_json::Value;
use user_service::{
    application::auth::Identity,
    infra::jwt_manager::{HmacJwtManager, JwtConfig},
    interface::jwt_manager::JwtManager,
};
use uuid::Uuid;

#[test]
fn tokens_contain_only_identity_and_token_metadata() {
    let secret = Uuid::new_v4().to_string();
    let key = DecodingKey::from_secret(secret.as_bytes());
    let config = JwtConfig::init_from_hashmap(&[("JWT_SECRET".into(), secret)].into()).unwrap();
    let jwt = HmacJwtManager::new(config).unwrap();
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
