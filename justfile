export COMPOSE_DISABLE_ENV_FILE := "1"

default:
    @just --list

init-env:
    sh scripts/init-env.sh

up:
    docker compose up --build -d --wait

down:
    docker compose down

db:
    docker compose up -d --wait postgres

migrate:
    DATABASE_URL="${DATABASE_URL:-postgres://${POSTGRES_USER:-service}:${POSTGRES_PASSWORD}@127.0.0.1:${POSTGRES_PORT:-5432}/${POSTGRES_DB:-users}}" cargo run --locked -- migrate

run:
    SECURE_COOKIES="${SECURE_COOKIES-false}" DATABASE_URL="${DATABASE_URL:-postgres://${POSTGRES_USER:-service}:${POSTGRES_PASSWORD}@127.0.0.1:${POSTGRES_PORT:-5432}/${POSTGRES_DB:-users}}" cargo run --locked -- api

outbox:
    DATABASE_URL="${DATABASE_URL:-postgres://${POSTGRES_USER:-service}:${POSTGRES_PASSWORD}@127.0.0.1:${POSTGRES_PORT:-5432}/${POSTGRES_DB:-users}}" NATS_URL="${NATS_URL:-nats://127.0.0.1:${NATS_PORT:-4222}}" cargo run --locked -- outbox

# Use an existing PostgreSQL 18 instance, or start a disposable one.
[positional-arguments]
test *args:
    #!/usr/bin/env bash
    set -euo pipefail
    if [[ -z "${TEST_DATABASE_URL:-}" ]]; then
        password=$(openssl rand -hex 24)
        id=$(docker run --rm -d --tmpfs /var/lib/postgresql \
            -e POSTGRES_PASSWORD="$password" -p 127.0.0.1::5432 postgres:18-alpine)
        containers=("$id")
        trap 'docker stop "${containers[@]}" >/dev/null' EXIT
        if [[ -z "${TEST_NATS_URL:-}" ]]; then
            nats=$(docker run --rm -d -p 127.0.0.1::4222 nats:2-alpine -js)
            containers+=("$nats")
            export TEST_NATS_URL="nats://$(docker port "$nats" 4222/tcp)"
        fi
        for attempt in {1..60}; do
            if docker exec "$id" pg_isready -h 127.0.0.1 -U postgres >/dev/null; then break; fi
            sleep 1
        done
        export TEST_DATABASE_URL="postgres://postgres:$password@$(docker port "$id" 5432/tcp)/postgres"
    fi
    cargo test --workspace --locked "$@"

fmt:
    cargo fmt --all
    cargo test --locked --test formatting

lint:
    cargo fmt --all -- --check
    cargo test --locked --test formatting
    cargo clippy --workspace --locked --all-targets -- -D warnings

openapi:
    cargo run --locked -- openapi-dump

openapi-check:
    cargo run --locked -- openapi-check
