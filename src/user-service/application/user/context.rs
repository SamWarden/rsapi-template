use crate::interface::{identity_provider::IdentityProvider, tx_manager::Transactions};
use std::sync::Arc;

pub struct UserContext {
    pub tx: Transactions,
    pub identity: Arc<Box<dyn IdentityProvider>>,
}
