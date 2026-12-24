#!/bin/sh
set -eu
umask 077

password=$(openssl rand -hex 24)
secret=$(openssl rand -hex 32)

# Never overwrite credentials for an existing database volume.
mkdir env
sed "s/^POSTGRES_PASSWORD=$/POSTGRES_PASSWORD=$password/" env.template/postgres.env.example > env/postgres.env
sed "s/:@/:$password@/" env.template/database.env.example > env/database.env
sed "s/^JWT_SECRET=$/JWT_SECRET=$secret/" env.template/api.env.example > env/api.env
cp env.template/outbox.env.example env/outbox.env
