# user-service

A Rust API template for email authentication, session management and user administration.
The service uses Axum, Froodi, SeaORM, PostgreSQL 18 and NATS JetStream.

## Start with Docker Compose

Install Docker with Compose v2 or newer, `just` and OpenSSL. Run `just init-env`
once on a fresh checkout. It creates a private, Git-ignored `env/` directory
from `env.template/*.env.example`, generates the database password and JWT secret, and
refuses to overwrite an existing directory.

```sh
just init-env
just up
curl -fsS http://127.0.0.1:8080/ready
```

`docker-compose.yaml` loads each service's settings through `env_file`.

| File | Used by | Settings |
| --- | --- | --- |
| `env/postgres.env` | PostgreSQL | Database name, user and password |
| `env/database.env` | API, migrations and outbox worker | Database URL, log level and output format |
| `env/api.env` | API | Listener, JWT secret, token lifetimes and cookie security |
| `env/outbox.env` | Outbox worker | NATS URL, polling interval and retention |

For an existing checkout, copy `env.template/outbox.env.example` to
`env/outbox.env` if that file is missing.
If you already have a database volume, keep its credentials. Set the same
password in `env/postgres.env` and the URL in `env/database.env` before starting
the stack. Keep the existing JWT secret to preserve signed tokens.

Compose starts PostgreSQL and NATS, applies migrations and runs the API on
`127.0.0.1:8080` and the outbox worker in separate containers. Use `just down`
to stop the stack and keep the database and JetStream volumes.

- [RapiDoc](http://127.0.0.1:8080/docs) displays the [OpenAPI document](http://127.0.0.1:8080/api-docs/openapi.json).
- `GET /health` checks the HTTP process. `GET /ready` also checks the database schema.
- `POSTGRES_PORT`, `NATS_PORT` and `API_PORT` override the host ports (5432, 4222 and 8080).
  The API listens on port 8080 inside the container.

## Run with Cargo

Install stable Rust with rustfmt and Clippy. After `just init-env`, start
PostgreSQL and export the generated local settings in your shell. The Cargo
recipes connect through the published host port.

```sh
just db
set -a
. ./env/postgres.env
. ./env/api.env
set +a
just migrate
just run
```

With an existing PostgreSQL 18 database, skip `just db` and export `DATABASE_URL`
and `JWT_SECRET`. The equivalent binary commands are `user-service migrate` and
`user-service api`. Migrations only use `DATABASE_URL`, `RUST_LOG` and `LOG_FORMAT`.

To run the worker locally, start JetStream with `docker compose up -d --wait nats`.
Run `just outbox` in another shell with the same database settings. The equivalent
binary command is `user-service outbox`. Only the API needs a JWT secret.

## Environment

The service reads the process environment at startup. It does not load `.env`
or TOML configuration files. The just recipes disable Compose's automatic
`.env` loading. When invoking Compose directly, set `COMPOSE_DISABLE_ENV_FILE=1`
for the same behavior.

| Variable | Binary default | Meaning |
| --- | --- | --- |
| `DATABASE_URL` | Required | PostgreSQL URL. `just init-env` generates the Compose URL. Cargo recipes default to the local database. |
| `JWT_SECRET` | Required for API | Random signing secret of at least 32 bytes. |
| `JWT_ACCESS_TTL` | `30m` | Lifetime of the access token and cookie. |
| `JWT_REFRESH_TTL` | `30d` | Lifetime of the refresh token, cookie and session. |
| `SERVER_ADDR` | `0.0.0.0:8080` | IP address and port for the HTTP listener. |
| `SECURE_COOKIES` | `true` | Require HTTPS for cookies. Local Compose and `just run` default to `false` for HTTP. |
| `NATS_URL` | `nats://127.0.0.1:4222` | JetStream server for the worker. Compose uses `nats://nats:4222`. |
| `OUTBOX_INTERVAL` | `1s` | Positive polling interval, for example `250ms`. |
| `OUTBOX_RETENTION` | `0s` | Time to keep rows after publication, for example `7d`. Zero disables deletion. |
| `RUST_LOG` | `info` | Log level or tracing filter, for example `info,tower_http=debug`. |
| `LOG_FORMAT` | `plain` | `plain` for text without ANSI colors or `json` for one JSON object per event. |

Each component defines its own settings type. The `load_config()` function in
`src/user-service/config.rs` reads and validates the environment, then `main`
passes the resulting `Config` to Froodi in application scope. Durations use
`humantime` syntax. JWT lifetimes must resolve to positive whole seconds. The refresh
lifetime must exceed the access lifetime and cannot exceed 365 days. For example,
to use a 90-minute access token and a one-day session, set these in
`env/api.env` for Compose or export them before running the binary.

```sh
JWT_ACCESS_TTL="1h 30m"
JWT_REFRESH_TTL=24h
```

For deployment, use HTTPS and explicitly set `SECURE_COOKIES=true`. Use separate
credentials for migration and runtime where appropriate.

## Transactional outbox

`UserService` and `AdminService` append events through `EventRepo` in the same
PostgreSQL transaction as the change. Initializing an administrator records
both user creation and administrator initialization. Repeating a status change
that already took effect produces no event. The API can commit while NATS is down.

The worker creates missing streams and publishes JSON with the event UUID,
type, UTC occurrence time and affected user ID. No credentials or profile
fields are included.

```json
{
  "id": "01977c3e-979c-73ae-9258-86c6c174886d",
  "event_type": "user_created",
  "occurred_at": "2026-12-24T12:00:00Z",
  "data": {"user_id": "01977c3e-979c-73ae-9258-86c6c174886c"}
}
```

| Event type | Stream | Subject |
| --- | --- | --- |
| `user_created` | `USERS` | `users.created` |
| `user_updated` | `USERS` | `users.updated` |
| `user_activated` | `USERS` | `users.activated` |
| `user_deactivated` | `USERS` | `users.deactivated` |
| `admin_initialized` | `ADMINS` | `admins.initialized` |

Each tick locks up to 100 pending rows with `FOR UPDATE SKIP LOCKED`, so
workers can run concurrently. Publication runs concurrently within the batch.
Only JetStream acknowledgements set `published_at`. Failures remain pending
and rows with fewer failures go first. Cleanup removes up to 100 expired
published rows per tick. The retention setting applies only to PostgreSQL.

Delivery is at least once. A crash after publication but before commit can
lead to a retry. The worker reuses the event UUID as `Nats-Msg-Id` and treats
duplicate acknowledgements as success. New streams have a 24-hour deduplication
window. Existing streams must cover the subjects above and have a window of
at least 24 hours. Consumers should also deduplicate by `id` to handle later
retries and redeliveries.

## First administrator

**Initialize the administrator before opening the service to public traffic.**
Anyone who can reach the initialization endpoint while the database has no
administrator can claim the first account. Restrict access during setup.

```sh
api=http://127.0.0.1:8080/api/v1
curl -fsS "$api/admins/initialized"
curl -fsS "$api/admins/initialize" -H 'Content-Type: application/json' \
  -d '{"email":"admin@example.org","password":"replace-this-password","username":"admin","first_name":"Ada"}'
```

Initialization creates a new user and a corresponding row in `admins`. It returns
`user_id`. An existing email or username, or an already initialized service,
returns 409. Sign in through the regular login endpoint.

```sh
jar=$(mktemp)
curl -fsS -c "$jar" "$api/auth/email/login" -H 'Content-Type: application/json' \
  -d '{"email":"admin@example.org","password":"replace-this-password"}'
curl -fsS -b "$jar" "$api/users/me"
curl -fsS -b "$jar" "$api/users?status=active&sort_by=username&order_by=asc&limit=10"
curl -fsS -b "$jar" -c "$jar" -X POST "$api/auth/refresh"
curl -fsS -b "$jar" -c "$jar" -X POST "$api/auth/logout"
rm "$jar"
```

## HTTP contract

All paths below are relative to `/api/v1`. Send JSON for requests with bodies.

| Method and path | Access | Result |
| --- | --- | --- |
| `POST /auth/email/signup` | Public | 201, user and session IDs, both cookies |
| `POST /auth/email/login` | Public | 200, user and session IDs, both cookies |
| `POST /auth/refresh` | Refresh cookie | 200, same IDs and two replacement cookies |
| `POST /auth/logout` | Access cookie | 204, clear cookies and revoke the identified session |
| `GET /admins/initialized` | Public | 200, `{"initialized":true}` or `false` |
| `POST /admins/initialize` | One-time setup | 201, user ID |
| `GET /users/me`, `PUT /users/me` | Signed in | Read or update your profile |
| `POST /users` | Admin | 201, `{user_id}` without a session or cookies |
| `GET /admins`, `GET /users` | Admin | Filtered page of profiles |
| `GET /users/{id}` | Admin | Read one profile |
| `PUT /users/{id}` | Profile owner or admin | Update one profile |
| `POST /users/{id}/deactivate` | Admin | 204, disable login and revoke all sessions |
| `POST /users/{id}/activate` | Admin | 204, allow login again |

Signup, administrator initialization and `POST /users` require `email`,
`password`, `username` and `first_name`.
`last_name` is optional. Email is validated locally and stored with its original
capitalization. Sign-in and uniqueness checks ignore case.
No email is sent. Passwords require at least 10 characters and are stored as
Argon2id hashes. Usernames are case-sensitive and unique, with at least five
ASCII letters, digits or underscores. The domain service checks availability,
and a unique database constraint handles competing writes.

An administrator can use `POST /users` to create an active, regular user.
The administrator stays signed in. The new user signs in separately through
`POST /auth/email/login`.

Both PUT endpoints preserve omitted `username` and `first_name` fields.
Each update replaces `last_name`. A string sets the surname. An omitted field
or an explicit `null` clears it. Names are trimmed and cannot be blank.
Administrators cannot deactivate themselves. Reactivation never restores
revoked sessions.

Both list endpoints accept repeated `user_id` and `status` parameters. Values
within one filter are alternatives. Different filters are combined with AND.

```text
GET /api/v1/users?user_id=<uuid1>&user_id=<uuid2>&status=active&status=inactive&sort_by=username&order_by=desc&limit=20&offset=0
```

Sort by any profile field. Defaults are `created_at`, `desc`, limit 20 (1–100)
and offset 0. The response includes `data` and `pagination` with `limit`,
`offset` and the filtered `total` before pagination.

### Error responses

Every error response includes `code`, `message` and `data`. Use `code` for client
logic. For a username or email conflict (HTTP 409), `data` contains only the
conflicting value submitted by the caller. Email retains the submitted case.
All other errors return `"data": null`.

```json
{
  "code": "USERNAME_ALREADY_EXISTS",
  "message": "Username already registered",
  "data": {"username": "alice"}
}
```

```json
{
  "code": "EMAIL_ALREADY_EXISTS",
  "message": "Email already registered",
  "data": {"email": "Alice@example.org"}
}
```

```json
{
  "code": "FORBIDDEN",
  "message": "Access denied",
  "data": null
}
```

### Sessions

Signup, login and refresh return `{user_id, session_id}` and set two HttpOnly,
SameSite=Lax cookies. By default, the access JWT lasts 30 minutes at `/`. The refresh JWT
lasts 30 days at `/api/v1/auth/refresh`. The server stores its SHA-256 digest.
Only one refresh with a given token can succeed. Clients should serialize
refresh requests and retain both replacement cookies.

JWTs identify a user and session with `user_id` and `session_id`. The remaining
claims control expiration (`exp`), token type (`kind`) and uniqueness (`jti`).
Protected endpoints and logout require `kind="access"` when a token is supplied.
Refresh requires `kind="refresh"`. A type mismatch returns HTTP 401.
Permissions are always read from PostgreSQL, so changes to administrator
membership take effect on the next request with the same access token.

Logout uses the access cookie because browsers only send the refresh cookie
to its own path. If access has
expired, refresh before logging out to revoke the server session. Without an
access cookie logout only clears the browser cookies.

## Development

```sh
just lint
just test
just openapi
just openapi-check
```

`just test` starts disposable PostgreSQL 18 and NATS JetStream containers on random
loopback ports with the database files on tmpfs. To reuse a dedicated test server, set
`TEST_DATABASE_URL` to a maintenance
database such as `postgres` with a role that can create databases, and run
`cargo test --workspace --locked`. When using an existing database, set
`TEST_NATS_URL` to a dedicated JetStream test server to include the publish
and retry test. The suite migrates a fresh template once,
closes its pool, clones a database per case with `CREATE DATABASE ... TEMPLATE`
and drops the clones and template afterwards. Tests exercise the Axum router
with the same Froodi providers as the server.

Run a group or a single case by passing a name filter.

```sh
just test post_auth_refresh
just test post_auth_refresh::rejects_previous_token_immediately
```

API tests live in `tests/integration/api`, grouped by endpoint. Register each
scenario with `suite.test` so it gets its own database, including each row of
a parameterized test. Use `tests/generators` to prepare users and sessions,
then send the request under test through the client. The helpers in
`tests/responses` describe the expected JSON. `assert_response` checks the
status and exact body, including UUIDs and RFC 3339 timestamps.
`assert_error_response` checks the status, error code, a nonempty message and
`data: null`. Use the conflict response helpers for errors with data.
Database and transaction tests live in `tests/integration/db.rs`.

Use the injected `Clock::now()` for profile timestamps, JWT deadlines and
session expiry checks. User and session IDs use `Uuid::now_v7()` independently
of the application clock. Froodi shares one
`UtcClock` per application. In a `suite.container_test`, resolve it with
`app.get::<UtcClock>().await.unwrap()` and call `set_time(time)` to freeze
UTC time. A second call moves the clock without sleeping. Only tests call
`set_time`, and each case has its own clock.

The source root is `src/user-service`. HTTP controllers live in
`presentation/api/controllers`. Each controller defines its own routes.
`presentation/api/router.rs` groups authentication, administrator and user
routes under `/api/v1` and mounts the health checks at the root.

Each use case lives in a feature's `application/*/command` or
`application/*/query` module. For example, `GetUserMe` reads the caller's
profile from the active session. `GetUser` requires a user ID and administrator
access. Froodi injects each handler's dependencies directly. The database pool,
JWT manager and password hasher live for the lifetime of the application.

`AuthService` opens sessions on login and signup and rotates tokens on refresh.
Each handler runs its operation in a write transaction. All three account
creation paths call `UserService::create`, which validates and hashes the
password inside that transaction. The Argon2 implementation of `PasswordHasher`
in the infrastructure layer generates a fresh random salt for each password.
The repository stores the algorithm, parameters, salt and hash together as
one PHC string in `users.password_hash`.

Froodi supplies Axum request parts when constructing `JwtIdentityProvider`.
The provider's only method, `get_identity()`, verifies the access JWT and
returns its user and session IDs. A missing cookie yields no identity.
Handlers call `get_identity()` before opening a transaction. Protected endpoints
return HTTP 401 for a missing or invalid access token. Logout without an access
cookie clears both cookies and returns HTTP 204 without using the database.

Inside the transaction, protected handlers pass the identity to
`UserAccessControl` or `AdminAccessControl` before performing the operation.
Each `ensure_can_*` method returns `Result<()>`. Both access controls use
`UserGateway` to check the session and account in a single query that selects
only the administrator membership flag.

Each request gets its own `DbSession`. Froodi shares it between the transaction
manager and two SeaORM `ConnectionTrait` adapters. Inject `TransactionalConnection`
into repositories to require an active transaction for every statement. Inject
`ReadConnection` into readers to use the current transaction when present and
the pool otherwise. Both adapters select the connection at execution time.

Wrap command logic in `tx.read_write(async { ... }).await` (PostgreSQL
`READ WRITE`, `READ COMMITTED`). Use `tx.read_only(async { ... }).await` for
queries (`READ ONLY`, `REPEATABLE READ`). A query sees a single snapshot
across the permission check, pagination count and results.

Both methods commit on `Ok` and await rollback on `Err`. Log successful
changes after the method returns. A request can run successive transactions
but cannot nest them. The transaction future owns the transaction, so
cancellation lets SeaORM roll it back even if the request remains alive.

The `interface` module defines traits for handlers, authentication and transactions.
Repository, reader and gateway traits live in `interface/repo`, `interface/reader`
and `interface/gateway`. Their SeaORM implementations follow the same layout
under `infra/db`. Use SeaORM entities and SeaQuery expressions for database operations.
Profile reads use a partial model that excludes the password hash.
The first administrator is created under a PostgreSQL transaction-level
advisory lock because an empty table has no administrator row to lock.

Repositories and readers keep shared operations in `common.rs`.
For example, the user and admin readers share filtering, sorting and pagination.
Keep database models in `infra/db/schema` and mappings between database and
application types in `infra/db/converters`.

Business rules live in `domain` and dependency registrations in `di.rs`.
Add schema changes to the `migration` crate and regenerate `openapi.yaml`
after changing the HTTP contract.

Keep `mod.rs` files limited to module declarations and re-exports. Put
implementations in modules named for their purpose.

Place public methods before private helpers for each type. Follow the same
order for module functions. Restricted visibility such as `pub(crate)` counts
as public for this rule. The rule skips trait implementations.
Both `just fmt` and `just lint` run the formatting test after rustfmt.
Move any reported methods manually. CI runs the same test with `cargo test`.

## Continuous integration

On pushes and pull requests, GitHub Actions runs `lint` and `test` in parallel.
The lint job runs rustfmt and Clippy. The test job starts PostgreSQL 18
and NATS JetStream, runs the workspace tests
and checks OpenAPI drift. It uses the same database template and per-test
clones as local runs.

After both jobs pass, `build` builds the release image once. Compose runs
migrations and starts the API and worker with that image, then CI checks `/ready`.

### Optional image publishing

To publish on pushes to `main`, configure these values under **Settings →
Secrets and variables → Actions**.

| Name | Type | Value |
| --- | --- | --- |
| `REGISTRY_HOST` | Variable | Registry host, optionally with a port, e.g. `ghcr.io` |
| `REGISTRY_USERNAME` | Secret | Registry login |
| `REGISTRY_PASSWORD` | Secret | Password or token with push access |
| `REGISTRY_IMAGE` | Optional variable | Repository path without host or tag, e.g. `my-org/user-service`. Defaults to `user-service`. |

When all required values are set and the readiness check passes, CI pushes
the tested image to `REGISTRY_HOST/REGISTRY_IMAGE` with two tags, the full
commit SHA and `latest`. Pull requests, other branches, tags and incomplete
registry settings skip login and publishing. If configured credentials are
rejected or a push fails, the build job fails.
