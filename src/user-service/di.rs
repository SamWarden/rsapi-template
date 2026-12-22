use crate::{infra::jwt_manager::HmacJwtManager, presentation::api::HttpConfig};
use froodi::async_impl::{Container, TypedContainer, TypedContainerExt as _};
use froodi::{ResolveErrorKind, fragment, registry};
use sea_orm::DatabaseConnection;

#[fragment(pub infrastructure(database, http, jwt))]
registry! {
    use std::sync::Arc;
    use froodi::{DefaultScope::App, Inject, boxed, instance};
    use tokio::sync::Semaphore;
    use crate::{
        application::{auth::AuthContext, user::UserContext},
        infra::{
            db::tx_manager::SeaOrmTxManager,
            identity_provider::JwtIdentityProvider,
            passwords::ArgonPasswords,
        },
        interface::{
            identity_provider::IdentityProvider,
            jwt_manager::JwtManager,
            password_hasher::PasswordHasher,
            tx_manager::TxManager,
        },
    };
    scope(App) [
        provide(instance(http)),
        provide(instance(database)),
        provide(|Inject(pool)| async move { Ok(boxed!(SeaOrmTxManager { pool }; TxManager)) }),
        provide(move || Ok(boxed!(jwt.clone(); JwtManager))),
        provide(|| Ok(boxed!(ArgonPasswords { semaphore: Arc::new(Semaphore::new(4)) }; PasswordHasher))),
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
    http: HttpConfig,
    jwt: HmacJwtManager,
) -> Result<Container, ResolveErrorKind> {
    let container = TypedContainer::new(registry! {
        extend_fragment(infrastructure!(database,http,jwt), handlers!()),
    });
    container.get::<DatabaseConnection>().await?;
    Ok(container.into_container())
}
