pub mod command;
pub mod dto;
pub mod query;

use super::{access_control::IdentityProvider, db::Transactions};
use std::sync::Arc;

pub struct UserContext {
    pub tx: Transactions,
    pub identity: Arc<Box<dyn IdentityProvider>>,
}
