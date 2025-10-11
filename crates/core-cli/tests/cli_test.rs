//! Tests for the core-cli functionality

use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_cli_version() {
    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("--version");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("core-web"));
}

#[test]
fn test_cli_help() {
    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Core Web Platform Management CLI"));
}

#[test]
fn test_cli_start_help() {
    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("start").arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Start the core-web server"));
}

#[test]
fn test_cli_config_help() {
    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("config").arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Manage configuration"));
}

#[test]
fn test_cli_db_help() {
    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("db").arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Database operations"));
}

#[test]
fn test_cli_monitor_help() {
    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("monitor").arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Monitoring and diagnostics"));
}

#[test]
fn test_cli_plugins_help() {
    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("plugins").arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Plugin management"));
}

#[test]
fn test_cli_sdk_help() {
    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("sdk").arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("SDK generation"));
}

#[test]
fn test_cli_start_command() {
    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("start");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Starting core-web server"));
}

#[test]
fn test_cli_stop_command() {
    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("stop");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Stopping core-web server"));
}

#[test]
fn test_cli_status_command() {
    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("status");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Checking core-web server status"));
}

#[test]
fn test_cli_health_command() {
    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("health");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Running health checks"))
        .stdout(predicate::str::contains("All health checks passed"));
}

#[test]
fn test_cli_config_commands() {
    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("config").arg("show");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Showing current configuration"));

    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("config").arg("generate").arg("--output").arg("test_config.toml");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Generating default configuration"));
}

#[test]
fn test_cli_sdk_commands() {
    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("sdk").arg("rest").arg("--output").arg("./test-rest-sdk");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Generating REST SDK"));

    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("sdk").arg("grpc").arg("--output").arg("./test-grpc-sdk");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Generating gRPC SDK"));

    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("sdk").arg("mobile").arg("--platform").arg("ios").arg("--output").arg("./test-ios-sdk");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Generating ios mobile SDK"));
}

#[test]
fn test_cli_logs_command() {
    let mut cmd = Command::cargo_bin("core-cli").unwrap();
    cmd.arg("logs").arg("--lines").arg("50");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Displaying last 50 lines of logs"));
}