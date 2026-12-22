use crate::config::AuthConfig;
use froodi::async_impl::{Container, TypedContainer, TypedContainerExt as _};
use froodi::{ResolveErrorKind, fragment, registry};
use sea_orm::DatabaseConnection;
use secrecy::SecretString;

#[fragment(pub infrastructure(database, cfg, key))]
registry! {
    use std::sync::Arc;
    use froodi::{DefaultScope::App, Inject, boxed, instance};
    use tokio::sync::Semaphore;
    use crate::{
        application::{db::TxManager,access_control::IdentityProvider,auth::{JwtManager,PasswordHasher,AuthContext},user::UserContext},
        infra::{db::tx_manager::SeaOrmTxManager,identity_provider::JwtIdentityProvider,jwt_manager::HmacJwtManager,passwords::ArgonPasswords},
    };
    scope(App) [
        provide(instance(cfg)),
        provide(instance(key)),
        provide(instance(database)),
        provide(|Inject(pool)| async move { Ok(boxed!(SeaOrmTxManager(pool); TxManager)) }),
        provide(|Inject(cfg), Inject(key): Inject<SecretString>| async move {
            Ok(boxed!(HmacJwtManager::new(cfg, &key); JwtManager))
        }),
        provide(|| Ok(boxed!(ArgonPasswords(Arc::new(Semaphore::new(4))); PasswordHasher))),
        provide(|Inject(jwt), Inject(tx)| async move { Ok(boxed!(JwtIdentityProvider {jwt,tx}; IdentityProvider)) }),
        provide(|Inject(tx), Inject(jwt), Inject(passwords)| async move { Ok(AuthContext {tx,jwt,passwords}) }),
        provide(|Inject(tx), Inject(identity)| async move { Ok(UserContext {tx,identity}) }),
    ],
}

#[fragment(pub handlers)]
registry! {
    use froodi::{DefaultScope::Request,Inject};
    use crate::application::{
        admin::{command::initialize::InitializeHandler,query::initialized::InitializedHandler},
        auth::command::{login::LoginHandler,logout::LogoutHandler,refresh::RefreshHandler},
        user::{command::{create_user::CreateUserHandler,update_user::UpdateUserHandler,set_status::SetStatusHandler},
               query::{get_user::GetUserHandler,get_users::ListUsersHandler}},
    };
    scope(Request) [
        provide(|Inject(ctx)| async move { Ok(CreateUserHandler {ctx}) }),
        provide(|Inject(ctx)| async move { Ok(LoginHandler {ctx}) }),
        provide(|Inject(ctx)| async move { Ok(RefreshHandler {ctx}) }),
        provide(|Inject(ctx)| async move { Ok(LogoutHandler {ctx}) }),
        provide(|Inject(ctx)| async move { Ok(InitializeHandler {ctx}) }),
        provide(|Inject(tx)| async move { Ok(InitializedHandler {tx}) }),
        provide(|Inject(ctx)| async move { Ok(GetUserHandler {ctx}) }),
        provide(|Inject(ctx)| async move { Ok(ListUsersHandler {ctx}) }),
        provide(|Inject(ctx)| async move { Ok(UpdateUserHandler {ctx}) }),
        provide(|Inject(ctx)| async move { Ok(SetStatusHandler {ctx}) }),
    ],
}

pub async fn init(
    database: DatabaseConnection,
    cfg: AuthConfig,
    key: SecretString,
) -> Result<Container, ResolveErrorKind> {
    let container = TypedContainer::new(registry! {
        extend_fragment(infrastructure!(database,cfg,key), handlers!()),
    });
    container.get::<DatabaseConnection>().await?;
    Ok(container.into_container())
}
