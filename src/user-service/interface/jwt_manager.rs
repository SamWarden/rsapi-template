use crate::{
    application::auth::{AuthResult, Identity},
    domain::{errors::Result, session::Session},
};

pub trait JwtManager: Send + Sync {
    fn issue(&self, identity: Identity) -> Result<(AuthResult, Session)>;
    fn access(&self, token: &str) -> Result<Identity>;
    fn refresh(&self, token: &str) -> Result<Identity>;
    fn fingerprint(&self, token: &str) -> Vec<u8>;
}
