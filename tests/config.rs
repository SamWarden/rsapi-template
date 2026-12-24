use std::{env, fs, process::Command};

fn startup_error(command: &mut Command) -> String {
    let output = command.output().unwrap();
    assert!(!output.status.success());
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn api_reads_only_the_process_environment() {
    let dir = env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    fs::create_dir(&dir).unwrap();
    fs::write(
        dir.join(".env"),
        "JWT_SECRET=should-not-be-read-by-the-service-123\n",
    )
    .unwrap();
    let error = startup_error(
        Command::new(env!("CARGO_BIN_EXE_user-service"))
            .current_dir(&dir)
            .env_clear()
            .arg("api"),
    );
    fs::remove_file(dir.join(".env")).unwrap();
    fs::remove_dir(dir).unwrap();
    assert!(
        error.contains("JWT_SECRET") && error.contains("missing"),
        "{error}"
    );
}

#[test]
fn invalid_api_settings_fail_before_connecting() {
    for (name, value) in [
        ("SERVER_ADDR", "invalid-address"),
        ("SECURE_COOKIES", "not-a-bool"),
        ("JWT_SECRET", "too-short"),
        ("JWT_ACCESS_TTL", "0s"),
        ("JWT_ACCESS_TTL", "5ms"),
        ("JWT_ACCESS_TTL", "nonsense"),
        ("JWT_REFRESH_TTL", "10m"),
        ("JWT_REFRESH_TTL", "366d"),
        ("DATABASE_URL", "invalid-url"),
        ("DATABASE_URL", "https://example.org"),
        ("RUST_LOG", "invalid==filter"),
        ("LOG_FORMAT", "xml"),
    ] {
        let error = startup_error(
            Command::new(env!("CARGO_BIN_EXE_user-service"))
                .env_clear()
                .env("JWT_SECRET", uuid::Uuid::new_v4().to_string())
                .env(name, value)
                .arg("api"),
        );
        assert!(error.contains(name), "{name}: {error}");
        assert!(
            !error.contains(value),
            "{name} value leaked in startup error"
        );
    }
}

#[test]
fn migration_ignores_api_settings() {
    let error = startup_error(
        Command::new(env!("CARGO_BIN_EXE_user-service"))
            .env_clear()
            .env("JWT_ACCESS_TTL", "invalid")
            .arg("migrate"),
    );
    assert!(error.contains("DATABASE_URL"), "{error}");
}

#[test]
fn api_accepts_human_readable_durations() {
    let error = startup_error(
        Command::new(env!("CARGO_BIN_EXE_user-service"))
            .env_clear()
            .env("JWT_SECRET", uuid::Uuid::new_v4().to_string())
            .env("JWT_ACCESS_TTL", "1h 30m")
            .env("JWT_REFRESH_TTL", "24h")
            .arg("api"),
    );
    assert!(error.contains("DATABASE_URL"), "{error}");
}

#[test]
fn outbox_validates_its_own_settings() {
    for (name, value) in [
        ("OUTBOX_INTERVAL", "0s"),
        ("OUTBOX_INTERVAL", "invalid"),
        ("OUTBOX_RETENTION", "-1d"),
        ("NATS_URL", "https://example.org"),
    ] {
        let error = startup_error(
            Command::new(env!("CARGO_BIN_EXE_user-service"))
                .env_clear()
                .env(name, value)
                .arg("outbox"),
        );
        assert!(error.contains(name), "{error}");
    }
    let error = startup_error(
        Command::new(env!("CARGO_BIN_EXE_user-service"))
            .env_clear()
            .env("OUTBOX_INTERVAL", "250ms")
            .env("OUTBOX_RETENTION", "7d")
            .arg("outbox"),
    );
    assert!(error.contains("DATABASE_URL"), "{error}");
}
