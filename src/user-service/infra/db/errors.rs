use crate::domain::{errors::Error, user::User};
use sea_orm::{DbErr, RuntimeErr};

impl From<DbErr> for Error {
    fn from(err: DbErr) -> Self {
        Self::Unexpected(err.into())
    }
}

pub(super) fn user_write_error(err: DbErr, user: &User) -> Error {
    if let DbErr::Exec(RuntimeErr::SqlxError(e)) | DbErr::Query(RuntimeErr::SqlxError(e)) = &err
        && let Some(db) = e.as_database_error()
    {
        match db.constraint() {
            Some("users_username_key") => {
                return Error::UsernameTaken {
                    username: user.username.clone(),
                };
            }
            Some("users_email_key") => {
                return Error::EmailTaken {
                    email: user.email.clone(),
                };
            }
            _ => {}
        }
    }
    err.into()
}
