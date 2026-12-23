use crate::{
    application::user::dto::Registration,
    domain::{
        errors::Result,
        user::{NewUser, PasswordService},
    },
};

pub(crate) async fn prepare_registration(
    input: Registration,
    password_service: &PasswordService,
) -> Result<NewUser> {
    let password_hash = password_service.hash_new_password(input.password).await?;
    Ok(NewUser {
        email: input.email,
        username: input.username,
        first_name: input.first_name,
        last_name: input.last_name,
        password_hash,
    })
}
