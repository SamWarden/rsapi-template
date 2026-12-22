use crate::{infra::jwt_manager::HmacJwtManager, presentation::api::HttpConfig};
use froodi::async_impl::{Container, TypedContainer, TypedContainerExt as _};
use froodi::{ResolveErrorKind, fragment, registry};
use sea_orm::DatabaseConnection;

#[fragment(pub infrastructure(database, http, jwt))]
registry! {
    use axum::http::request::Parts;
    use std::sync::Arc;
    use froodi::{DefaultScope::{App, Request}, Inject, InjectCustom, instance};
    use tokio::sync::Semaphore;
    use crate::{
        application::user::access_control::UserAccessControl,
        domain::{admin::AdminService, user::UserService},
        infra::{
            db::{
                Admins, DbSession, ReadConnection, SeaOrmAdminReader, SeaOrmSessionReader,
                SeaOrmUserReader, Sessions, TransactionalConnection, Users, tx_manager::SeaOrmTxManager,
            },
            identity_provider::JwtIdentityProvider,
            jwt_manager::HmacJwtManager,
            passwords::ArgonPasswords,
        },
    };
    scope(App) [
        provide(instance(http)),
        provide(instance(database)),
        provide(instance(jwt)),
        provide(|| Ok(UserAccessControl)),
        provide(|| Ok(ArgonPasswords { semaphore: Arc::new(Semaphore::new(4)) })),
    ],
    scope(Request) [
        provide(|Inject(pool)| async move { Ok(DbSession::new(pool)) }),
        provide(|Inject(session)| async move { Ok(SeaOrmTxManager { session }) }),
        provide(|Inject(session)| async move { Ok(TransactionalConnection::new(session)) }),
        provide(|Inject(session)| async move { Ok(ReadConnection::new(session)) }),
        provide(|Inject(db)| async move { Ok(Users { db }) }),
        provide(|Inject(db)| async move { Ok(Admins { db }) }),
        provide(|Inject(db)| async move { Ok(Sessions { db }) }),
        provide(|Inject(db)| async move { Ok(SeaOrmUserReader { db }) }),
        provide(|Inject(db)| async move { Ok(SeaOrmAdminReader { db }) }),
        provide(|Inject(db)| async move { Ok(SeaOrmSessionReader { db }) }),
        provide(|
            InjectCustom(Inject(parts)): InjectCustom<Inject<Parts>>,
            Inject(jwt): Inject<HmacJwtManager>,
            Inject(session_reader): Inject<SeaOrmSessionReader>,
        | async move {
            let access_token = crate::presentation::api::access_token(&parts.headers);
            Ok(JwtIdentityProvider { jwt, session_reader, access_token })
        }),
        provide(|Inject(user_repo): Inject<Users>| async move {
            Ok(UserService { user_repo })
        }),
        provide(|Inject(user_service), Inject(admin_repo): Inject<Admins>| async move {
            Ok(AdminService { user_service, admin_repo })
        }),
    ],
}

#[fragment(pub handlers)]
registry! {
    use froodi::{DefaultScope::Request, Inject};
    use crate::{
        application::{
            admin::{
                command::initialize::InitializeHandler,
                query::{get_admins::ListAdminsHandler, initialized::InitializedHandler},
            },
            auth::command::{login::LoginHandler, logout::LogoutHandler, refresh::RefreshHandler},
            user::{
                command::{
                    create_user::CreateUserHandler, set_status::SetStatusHandler,
                    update_user::UpdateUserHandler, update_user_me::UpdateUserMeHandler,
                },
                query::{get_user::GetUserHandler, get_users::ListUsersHandler},
            },
        },
        domain::{admin::AdminService, user::UserService},
        infra::{
            db::{SeaOrmAdminReader, SeaOrmUserReader, Sessions, tx_manager::SeaOrmTxManager},
            identity_provider::JwtIdentityProvider,
            jwt_manager::HmacJwtManager,
            passwords::ArgonPasswords,
        },
    };
    scope(Request) [
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(admin_service): Inject<AdminService>,
            Inject(password_hasher): Inject<ArgonPasswords>,
        | async move {
            Ok(InitializeHandler { tx, admin_service, password_hasher })
        }),
        provide(|
            Inject(admin_reader): Inject<SeaOrmAdminReader>,
        | async move {
            Ok(InitializedHandler { admin_reader })
        }),
        provide(|
            Inject(identity_provider): Inject<JwtIdentityProvider>,
            Inject(admin_reader): Inject<SeaOrmAdminReader>,
        | async move {
            Ok(ListAdminsHandler { identity_provider, admin_reader })
        }),
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(user_reader): Inject<SeaOrmUserReader>,
            Inject(password_hasher): Inject<ArgonPasswords>,
            Inject(user_service): Inject<UserService>,
            Inject(jwt): Inject<HmacJwtManager>,
            Inject(session_repo): Inject<Sessions>,
        | async move {
            Ok(LoginHandler { tx, user_reader, password_hasher, user_service, jwt, session_repo })
        }),
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(identity_provider): Inject<JwtIdentityProvider>,
            Inject(session_repo): Inject<Sessions>,
        | async move {
            Ok(LogoutHandler { tx, identity_provider, session_repo })
        }),
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(user_service): Inject<UserService>,
            Inject(jwt): Inject<HmacJwtManager>,
            Inject(session_repo): Inject<Sessions>,
        | async move {
            Ok(RefreshHandler { tx, user_service, jwt, session_repo })
        }),
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(user_service): Inject<UserService>,
            Inject(password_hasher): Inject<ArgonPasswords>,
            Inject(jwt): Inject<HmacJwtManager>,
            Inject(session_repo): Inject<Sessions>,
        | async move {
            Ok(CreateUserHandler { tx, user_service, password_hasher, jwt, session_repo })
        }),
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(identity_provider): Inject<JwtIdentityProvider>,
            Inject(access_control),
            Inject(user_service): Inject<UserService>,
        | async move {
            Ok(UpdateUserHandler { tx, identity_provider, access_control, user_service })
        }),
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(identity_provider): Inject<JwtIdentityProvider>,
            Inject(access_control),
            Inject(user_service): Inject<UserService>,
        | async move {
            Ok(UpdateUserMeHandler { tx, identity_provider, access_control, user_service })
        }),
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(identity_provider): Inject<JwtIdentityProvider>,
            Inject(user_service): Inject<UserService>,
            Inject(session_repo): Inject<Sessions>,
        | async move {
            Ok(SetStatusHandler { tx, identity_provider, user_service, session_repo })
        }),
        provide(|
            Inject(identity_provider): Inject<JwtIdentityProvider>,
            Inject(user_reader): Inject<SeaOrmUserReader>,
        | async move {
            Ok(GetUserHandler { identity_provider, user_reader })
        }),
        provide(|
            Inject(identity_provider): Inject<JwtIdentityProvider>,
            Inject(user_reader): Inject<SeaOrmUserReader>,
        | async move {
            Ok(ListUsersHandler { identity_provider, user_reader })
        }),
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
