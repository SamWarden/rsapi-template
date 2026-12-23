pub mod command;
mod dto;
mod registration;
mod service;

pub use dto::{AuthResult, Identity};
pub(crate) use registration::prepare_registration;
pub use service::AuthService;
