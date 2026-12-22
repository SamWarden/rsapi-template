#!/bin/sh
set -eu
umask 077

password=$(openssl rand -hex 24)
secret=$(openssl rand -hex 32)

# Never overwrite credentials for an existing database volume.
mkdir env
sed "s/^POSTGRES_PASSWORD=$/POSTGRES_PASSWORD=$password/" env.template/postgres.env > env/postgres.env
sed "s/:@/:$password@/" env.template/database.env > env/database.env
sed "s/^JWT_SECRET=$/JWT_SECRET=$secret/" env.template/api.env > env/api.env
