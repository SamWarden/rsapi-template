use crate::{
    application::user::dto::Registration,
    domain::{
        errors::{Error, Result},
        user::NewUser,
    },
    interface::password_hasher::PasswordHasher,
};

pub(crate) async fn prepare_registration(
    input: Registration,
    password_hasher: &dyn PasswordHasher,
) -> Result<NewUser> {
    if input.password.chars().count() < 10 {
        return Err(Error::WeakPassword);
    }
    let password_hash = password_hasher.hash(input.password).await?;
    Ok(NewUser {
        email: input.email,
        username: input.username,
        first_name: input.first_name,
        last_name: input.last_name,
        password_hash,
    })
}
