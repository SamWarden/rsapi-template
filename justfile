set dotenv-load

default:
    @just --list

# Generate development secrets once, without replacing an existing configuration.
init:
    #!/usr/bin/env bash
    set -euo pipefail
    umask 077
    set -C
    printf 'POSTGRES_PASSWORD=%s\nJWT_SECRET=%s\n' "$(openssl rand -hex 24)" "$(openssl rand -hex 32)" > .env

up:
    docker compose up --build -d --wait

down:
    docker compose down

db:
    docker compose up -d --wait postgres

migrate:
    DATABASE_URL="${DATABASE_URL:-postgres://service:${POSTGRES_PASSWORD}@127.0.0.1:${POSTGRES_PORT:-5432}/users}" cargo run --locked -- migrate

run:
    DATABASE_URL="${DATABASE_URL:-postgres://service:${POSTGRES_PASSWORD}@127.0.0.1:${POSTGRES_PORT:-5432}/users}" cargo run --locked -- api

# Use an existing PostgreSQL 18 instance, or start a disposable one.
test:
    #!/usr/bin/env bash
    set -euo pipefail
    if [[ -z "${TEST_DATABASE_URL:-}" ]]; then
        password=$(openssl rand -hex 24)
        id=$(docker run --rm -d -e POSTGRES_PASSWORD="$password" -p 127.0.0.1::5432 postgres:18-alpine)
        trap 'docker stop "$id" >/dev/null' EXIT
        for attempt in {1..60}; do
            if docker exec "$id" pg_isready -h 127.0.0.1 -U postgres >/dev/null; then break; fi
            sleep 1
        done
        export TEST_DATABASE_URL="postgres://postgres:$password@$(docker port "$id" 5432/tcp)/postgres"
    fi
    cargo test --workspace --locked

fmt:
    cargo fmt --all

lint:
    cargo fmt --all -- --check
    cargo clippy --workspace --locked --all-targets -- -D warnings

openapi:
    cargo run --locked -- openapi-dump

openapi-check:
    cargo run --locked -- openapi-check
