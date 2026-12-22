FROM rust:1-slim-trixie AS build
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY migration ./migration
COPY src ./src
RUN cargo build --locked --release --bin user-service

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && apt-get clean && rm -r /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /build/target/release/user-service /usr/local/bin/user-service
COPY configs/dev.toml configs/prod.toml ./configs/
ENV CONFIG_PATH=configs/prod.toml
USER 10001:10001
EXPOSE 8080
ENTRYPOINT ["user-service"]
CMD ["api"]
