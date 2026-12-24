use crate::config::Config;
use froodi::async_impl::{Container, TypedContainer, TypedContainerExt as _};
use froodi::{ResolveErrorKind, fragment, registry};
use sea_orm::DatabaseConnection;

#[fragment(pub infrastructure(config))]
registry! {
    use axum::http::request::Parts;
    use std::sync::Arc;
    use froodi::{DefaultScope::{App, Request}, Inject, InjectCustom, instance};
    use tokio::sync::Semaphore;
    use sea_orm::DatabaseConnection;
    use crate::{
        config::Config,
        application::{
            admin::access_control::AdminAccessControl, auth::AuthService,
            user::access_control::UserAccessControl,
        },
        domain::{admin::AdminService, user::UserService},
        infra::{
            clock::UtcClock,
            db::{
                Admins, DbSession, Events, ReadConnection, SeaOrmAdminReader, SeaOrmUserGateway,
                SeaOrmUserReader, Sessions, TransactionalConnection, Users, tx_manager::SeaOrmTxManager,
            },
            identity_provider::JwtIdentityProvider,
            jwt_manager::HmacJwtManager,
            passwords::ArgonPasswords,
        },
    };
    scope(App) [
        provide(instance(config)),
        provide(|Inject(config): Inject<Config>| Ok(config.http.clone())),
        provide(|| Ok(UtcClock::default())),
        provide(|Inject(config): Inject<Config>, Inject(clock): Inject<UtcClock>| {
            Ok(HmacJwtManager::new(&config.jwt, clock))
        }),
        provide(
            |Inject(config): Inject<Config>| async move {
                Ok(config.database.connect().await?)
            },
            finalizer = |pool: Arc<DatabaseConnection>| async move {
                if let Err(error) = pool.close_by_ref().await {
                    tracing::error!(%error, "Failed to close database pool");
                }
            },
        ),
        provide(|| Ok(ArgonPasswords { semaphore: Arc::new(Semaphore::new(4)) })),
    ],
    scope(Request) [
        provide(|Inject(pool)| async move { Ok(DbSession::new(pool)) }),
        provide(|Inject(session)| async move { Ok(SeaOrmTxManager { session }) }),
        provide(|Inject(session)| async move { Ok(TransactionalConnection::new(session)) }),
        provide(|Inject(session)| async move { Ok(ReadConnection::new(session)) }),
        provide(|Inject(db)| async move { Ok(Users { db }) }),
        provide(|Inject(db)| async move { Ok(Events { db }) }),
        provide(|Inject(db)| async move { Ok(Admins { db }) }),
        provide(|Inject(db), Inject(clock): Inject<UtcClock>| async move {
            Ok(Sessions { db, clock })
        }),
        provide(|Inject(db)| async move { Ok(SeaOrmUserReader { db }) }),
        provide(|Inject(db)| async move { Ok(SeaOrmAdminReader { db }) }),
        provide(|Inject(db), Inject(clock): Inject<UtcClock>| async move {
            Ok(SeaOrmUserGateway { db, clock })
        }),
        provide(|Inject(user_gateway): Inject<SeaOrmUserGateway>| async move {
            Ok(AdminAccessControl { user_gateway })
        }),
        provide(|Inject(user_gateway): Inject<SeaOrmUserGateway>| async move {
            Ok(UserAccessControl { user_gateway })
        }),
        provide(|
            InjectCustom(Inject(parts)): InjectCustom<Inject<Parts>>,
            Inject(jwt): Inject<HmacJwtManager>,
        | async move {
            let access_token = crate::presentation::api::access_token(&parts.headers);
            Ok(JwtIdentityProvider { jwt, access_token })
        }),
        provide(|
            Inject(clock): Inject<UtcClock>,
            Inject(event_repo): Inject<Events>,
            Inject(user_repo): Inject<Users>,
            Inject(password_hasher): Inject<ArgonPasswords>,
        | async move {
            Ok(UserService { clock, event_repo, user_repo, password_hasher })
        }),
        provide(|
            Inject(user_reader): Inject<SeaOrmUserReader>,
            Inject(user_service): Inject<UserService>,
            Inject(jwt): Inject<HmacJwtManager>,
            Inject(session_repo): Inject<Sessions>,
        | async move {
            Ok(AuthService { user_reader, user_service, jwt, session_repo })
        }),
        provide(|
            Inject(clock): Inject<UtcClock>,
            Inject(event_repo): Inject<Events>,
            Inject(user_service),
            Inject(admin_repo): Inject<Admins>,
        | async move {
            Ok(AdminService { clock, event_repo, user_service, admin_repo })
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
            auth::command::{
                login::LoginHandler, logout::LogoutHandler, refresh::RefreshHandler,
                signup_user::SignupUserHandler,
            },
            user::{
                command::{
                    activate_user::ActivateUserHandler, create_user::CreateUserHandler,
                    deactivate_user::DeactivateUserHandler,
                    update_user::UpdateUserHandler, update_user_me::UpdateUserMeHandler,
                },
                query::{
                    get_user::GetUserHandler, get_user_me::GetUserMeHandler,
                    get_users::ListUsersHandler,
                },
            },
        },
        domain::{admin::AdminService, user::UserService},
        infra::{
            db::{SeaOrmAdminReader, SeaOrmUserReader, Sessions, tx_manager::SeaOrmTxManager},
            identity_provider::JwtIdentityProvider,
        },
    };
    scope(Request) [
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(admin_service): Inject<AdminService>,
        | async move {
            Ok(InitializeHandler { tx, admin_service })
        }),
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(admin_reader): Inject<SeaOrmAdminReader>,
        | async move {
            Ok(InitializedHandler { tx, admin_reader })
        }),
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(access_control),
            Inject(identity_provider): Inject<JwtIdentityProvider>,
            Inject(admin_reader): Inject<SeaOrmAdminReader>,
        | async move {
            Ok(ListAdminsHandler { tx, identity_provider, access_control, admin_reader })
        }),
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(auth_service),
        | async move {
            Ok(LoginHandler { tx, auth_service })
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
            Inject(auth_service),
        | async move {
            Ok(RefreshHandler { tx, auth_service })
        }),
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(auth_service),
        | async move {
            Ok(SignupUserHandler { tx, auth_service })
        }),
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(identity_provider): Inject<JwtIdentityProvider>,
            Inject(access_control),
            Inject(user_service): Inject<UserService>,
        | async move {
            Ok(CreateUserHandler { tx, identity_provider, access_control, user_service })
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
            Inject(access_control),
            Inject(identity_provider): Inject<JwtIdentityProvider>,
            Inject(user_service): Inject<UserService>,
        | async move {
            Ok(ActivateUserHandler { tx, identity_provider, access_control, user_service })
        }),
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(access_control),
            Inject(identity_provider): Inject<JwtIdentityProvider>,
            Inject(user_service): Inject<UserService>,
            Inject(session_repo): Inject<Sessions>,
        | async move {
            Ok(DeactivateUserHandler { tx, identity_provider, access_control, user_service, session_repo })
        }),
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(access_control),
            Inject(identity_provider): Inject<JwtIdentityProvider>,
            Inject(user_reader): Inject<SeaOrmUserReader>,
        | async move {
            Ok(GetUserHandler { tx, identity_provider, access_control, user_reader })
        }),
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(access_control),
            Inject(identity_provider): Inject<JwtIdentityProvider>,
            Inject(user_reader): Inject<SeaOrmUserReader>,
        | async move {
            Ok(GetUserMeHandler { tx, identity_provider, access_control, user_reader })
        }),
        provide(|
            Inject(tx): Inject<SeaOrmTxManager>,
            Inject(access_control),
            Inject(identity_provider): Inject<JwtIdentityProvider>,
            Inject(user_reader): Inject<SeaOrmUserReader>,
        | async move {
            Ok(ListUsersHandler { tx, identity_provider, access_control, user_reader })
        }),
    ],
}

pub async fn init(config: Config) -> Result<Container, ResolveErrorKind> {
    let container = TypedContainer::new(registry! {
        extend_fragment(infrastructure!(config), handlers!()),
    });
    container.get::<DatabaseConnection>().await?;
    Ok(container.into_container())
}
