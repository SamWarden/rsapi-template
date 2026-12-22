use super::{AuthResult, Identity};
use crate::{
    domain::errors::Result,
    interface::{jwt_manager::JwtManager, repo::session::SessionRepo},
};
use uuid::Uuid;

pub(crate) async fn start_session(
    user_id: Uuid,
    jwt: &dyn JwtManager,
    session_repo: &dyn SessionRepo,
) -> Result<AuthResult> {
    let (tokens, session) = jwt.issue(Identity {
        user_id,
        session_id: Uuid::now_v7(),
    })?;
    session_repo.create(session).await?;
    Ok(tokens)
}
