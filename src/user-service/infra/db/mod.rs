mod reader;
mod repos;
pub mod tx_manager;
mod users;

use crate::domain::errors::Error;
use sea_orm::{DbErr, RuntimeErr};

impl From<DbErr> for Error {
    fn from(err: DbErr) -> Self {
        if let DbErr::Exec(RuntimeErr::SqlxError(e)) | DbErr::Query(RuntimeErr::SqlxError(e)) = &err
            && let Some(db) = e.as_database_error()
        {
            match db.constraint() {
                Some("users_username_key") => return Error::UsernameTaken,
                Some("users_email_key") => return Error::EmailTaken,
                _ => {}
            }
        }
        Self::Unexpected(err.into())
    }
}
