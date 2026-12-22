# user-service

A Rust API template for email authentication, session management and user administration.
The service uses Axum, Froodi, SeaORM and PostgreSQL 18.

## Start with Docker Compose

Install Docker with Compose v2 or newer, `just` and OpenSSL. Export secrets in
the shell that will run the commands. Generate these values once per installation
and keep them in a secret manager. Reuse the database password with the same volume.

```sh
export POSTGRES_PASSWORD="$(openssl rand -hex 24)"
export JWT_SECRET="$(openssl rand -hex 32)"
just up
curl -fsS http://127.0.0.1:8080/ready
```

Compose starts PostgreSQL, applies migrations and starts the API on
`127.0.0.1:8080`. Use `just down` to stop the stack and keep the database volume.

- [RapiDoc](http://127.0.0.1:8080/docs) displays the [OpenAPI document](http://127.0.0.1:8080/api-docs/openapi.json).
- `GET /health` checks the HTTP process. `GET /ready` also checks the database schema.
- `POSTGRES_PORT` and `API_PORT` override the Compose host ports (5432 and 8080).
  The API listens on port 8080 inside the container.

## Run with Cargo

Install stable Rust with rustfmt and Clippy. With the secrets exported above,
run the following commands instead of starting the whole stack.

```sh
just db
just migrate
just run
```

With an existing PostgreSQL 18 database, skip `just db` and export `DATABASE_URL`
and `JWT_SECRET`. The equivalent binary commands are `user-service migrate` and
`user-service api`. Migrations only use `DATABASE_URL` and `RUST_LOG`.

## Environment

The service reads the process environment at startup. It does not load `.env`
or TOML configuration files. The just recipes disable Compose's automatic
`.env` loading. When invoking Compose directly, set `COMPOSE_DISABLE_ENV_FILE=1`
for the same behavior.

| Variable | Binary default | Meaning |
| --- | --- | --- |
| `DATABASE_URL` | Required | PostgreSQL URL. Compose and the local just recipes can build it from `POSTGRES_PASSWORD`. |
| `JWT_SECRET` | Required for API | Random signing secret of at least 32 bytes. |
| `JWT_ACCESS_TTL` | `30m` | Lifetime of the access token and cookie. |
| `JWT_REFRESH_TTL` | `30d` | Lifetime of the refresh token, cookie and session. |
| `SERVER_ADDR` | `0.0.0.0:8080` | IP address and port for the HTTP listener. |
| `SECURE_COOKIES` | `true` | Require HTTPS for cookies. Local Compose and `just run` default to `false` for HTTP. |
| `RUST_LOG` | `info` | Tracing filter, for example `info,tower_http=debug`. |

Each component declares its typed settings with `envconfig`. Durations use
`humantime` syntax and must resolve to positive whole seconds. The refresh
lifetime must exceed the access lifetime and cannot exceed 365 days. For example,
to use a 90-minute access token and a one-day session, export these before startup.

```sh
export JWT_ACCESS_TTL="1h 30m"
export JWT_REFRESH_TTL=24h
```

For deployment, use HTTPS and explicitly set `SECURE_COOKIES=true`. Use separate
credentials for migration and runtime where appropriate.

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
Errors have the shape `{"code":"INVALID_USERNAME","message":"..."}`.

| Method and path | Access | Result |
| --- | --- | --- |
| `POST /auth/email/signup` | Public | 201, user and session IDs, both cookies |
| `POST /auth/email/login` | Public | 200, user and session IDs, both cookies |
| `POST /auth/refresh` | Refresh cookie | 200, same IDs and two replacement cookies |
| `POST /auth/logout` | Access cookie | 204, clear cookies and revoke the identified session |
| `GET /admins/initialized` | Public | 200, `{"initialized":true}` or `false` |
| `POST /admins/initialize` | One-time setup | 201, user ID |
| `GET /users/me`, `PUT /users/me` | Signed in | Read or update your profile |
| `GET /admins`, `GET /users` | Admin | Filtered page of profiles |
| `GET /users/{id}`, `PUT /users/{id}` | Admin | Read or update one profile |
| `POST /users/{id}/deactivate` | Admin | 204, disable login and revoke all sessions |
| `POST /users/{id}/activate` | Admin | 204, allow login again |

Signup and initialization require `email`, `password`, `username` and `first_name`.
`last_name` is optional. Email is validated locally and stored with its original
capitalization. Sign-in and uniqueness checks ignore case.
No email is sent. Passwords require at least 10 characters and are stored as
Argon2id hashes. Usernames are case-sensitive and unique, with at least five
ASCII letters, digits or underscores. The domain service checks availability,
and a unique database constraint handles competing writes.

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

### Sessions

Signup, login and refresh return `{user_id, session_id}` and set two HttpOnly,
SameSite=Lax cookies. By default, the access JWT lasts 30 minutes at `/`. The refresh JWT
lasts 30 days at `/api/v1/auth/refresh`. The server stores its SHA-256 digest.
Only one refresh with a given token can succeed. Clients should serialize
refresh requests and retain both replacement cookies.

Protected requests validate the access JWT and check the active session and
current administrator membership in PostgreSQL. Logout uses the access cookie
because browsers only send the refresh cookie to its own path. If access has
expired, refresh before logging out to revoke the server session. Without an
access cookie logout only clears the browser cookies.

## Development

```sh
just lint
just test
just openapi
just openapi-check
```

`just test` starts a disposable `postgres:18-alpine` container on a random loopback
port with the database files on tmpfs. To reuse a dedicated test server, set
`TEST_DATABASE_URL` to a maintenance
database such as `postgres` with a role that can create databases, and run
`cargo test --workspace --locked`. The suite migrates a fresh template once,
closes its pool, clones a database per case with `CREATE DATABASE ... TEMPLATE`
and drops the clones and template afterwards. Tests exercise the Axum router
with the same Froodi providers as the server.

The source root is `src/user-service`. Start with `presentation/api` for HTTP
routing, cookies, error mapping and OpenAPI. Each use case lives in a feature's
`application/*/command` or `application/*/query` module. Froodi injects each
handler's dependencies directly. The database pool, JWT manager and password
hasher live for the lifetime of the application.

Each request gets its own `DbSession`. Froodi shares it between the transaction
manager and two SeaORM `ConnectionTrait` adapters. Inject `TransactionalConnection`
into repositories to require an active transaction for every statement. Inject
`ReadConnection` into readers to use the current transaction when present and
the pool otherwise. Both adapters select the connection at execution time.

Call `tx.begin().await?` before writing and `tx.commit().await?` after all
operations succeed. Use `tx.rollback().await?` to discard changes explicitly.
SeaORM rolls back any unfinished transaction when the request session is
dropped, including on errors and cancellation.

The `interface` module defines traits for handlers, authentication and transactions.
Repository traits live in `interface/repo` and reader traits in `interface/reader`.
Their SeaORM implementations follow the same per-entity layout in `infra/db/repo`
and `infra/db/reader`. Each directory keeps shared operations in `common.rs`.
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

CI checks formatting, Clippy, tests and OpenAPI drift. A separate job builds
the release image and checks the running Compose stack.
