//! End-to-end configuration contract tests for the `wildside` binary.
//!
//! Every child process runs with a cleared environment and an isolated home,
//! so host configuration cannot affect the result and the parent process is
//! never mutated. The assertions cover the documented environment names, the
//! layering contract, and the exit-status and stream separation.

use camino::{Utf8Path, Utf8PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;
use wildside_fs::open_dir_and_file;

const BIN: &str = env!("CARGO_BIN_EXE_wildside");

/// Build a child command whose configuration search is confined to a fresh
/// temporary directory.
fn isolated_command() -> (TempDir, Command) {
    let dir = TempDir::new().expect("tempdir");
    let mut command = Command::new(BIN);
    command
        .current_dir(dir.path())
        .env_clear()
        .env("HOME", dir.path())
        .env("XDG_CONFIG_HOME", dir.path())
        .env("XDG_CONFIG_DIRS", dir.path());
    (dir, command)
}

fn workspace_path(dir: &TempDir) -> Utf8PathBuf {
    Utf8PathBuf::from_path_buf(dir.path().to_path_buf()).expect("utf-8 temp path")
}

fn write_file(path: &Utf8Path, contents: &str) {
    let (parent, name) = open_dir_and_file(path).expect("open temporary directory");
    parent
        .write(name.as_str(), contents.as_bytes())
        .expect("write configuration file");
}

fn run(command: &mut Command) -> Output {
    command.output().expect("run wildside")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn assert_failed(output: &Output) {
    assert_eq!(
        output.status.code(),
        Some(1),
        "the binary should exit with status 1, stderr: {}",
        stderr(output)
    );
    assert!(
        stdout(output).is_empty(),
        "a configuration failure should not write to stdout, got: {}",
        stdout(output)
    );
}

#[test]
fn missing_request_reports_documented_hint() {
    let (_dir, mut command) = isolated_command();
    let output = run(command.arg("solve"));

    assert_failed(&output);
    let message = stderr(&output);
    assert!(
        message.contains("missing request"),
        "stderr should name the missing setting, got: {message}"
    );
    assert!(
        message.contains("WILDSIDE_CMDS_SOLVE_REQUEST_PATH"),
        "stderr should advertise the documented environment variable, got: {message}"
    );
}

#[test]
fn documented_solve_environment_variable_is_read() {
    let (dir, mut command) = isolated_command();
    let request = workspace_path(&dir).join("from-environment.json");
    let output = run(command
        .env("WILDSIDE_CMDS_SOLVE_REQUEST_PATH", request.as_std_path())
        .arg("solve"));

    assert_failed(&output);
    let message = stderr(&output);
    assert!(
        message.contains("from-environment.json"),
        "the configured request path should reach validation, got: {message}"
    );
    assert!(
        message.contains("does not exist or is not a file"),
        "the resolved path should fail source validation, got: {message}"
    );
}

#[test]
fn explicit_positional_argument_beats_environment() {
    let (dir, mut command) = isolated_command();
    let root = workspace_path(&dir);
    let environment_request = root.join("environment-request.json");
    let cli_request = root.join("cli-request.json");
    let output = run(command
        .env(
            "WILDSIDE_CMDS_SOLVE_REQUEST_PATH",
            environment_request.as_std_path(),
        )
        .arg("solve")
        .arg(cli_request.as_std_path()));

    assert_failed(&output);
    let message = stderr(&output);
    assert!(
        message.contains("cli-request.json"),
        "the explicit positional path should win, got: {message}"
    );
    assert!(
        !message.contains("environment-request.json"),
        "the environment path should be displaced, got: {message}"
    );
}

#[test]
fn malformed_configuration_file_fails_without_stdout() {
    let (dir, mut command) = isolated_command();
    write_file(
        &workspace_path(&dir).join(".wildside.toml"),
        "not valid toml [",
    );

    let output = run(command.arg("solve"));
    assert_failed(&output);
    let message = stderr(&output);
    assert!(
        message.contains("failed to load configuration"),
        "stderr should report the configuration failure, got: {message}"
    );
}

#[cfg(feature = "store-sqlite")]
#[test]
fn ingest_reads_documented_environment_variables() {
    let (dir, mut command) = isolated_command();
    let root = workspace_path(&dir);
    let osm_pbf = root.join("missing.osm.pbf");
    let wikidata_dump = root.join("missing-wikidata.json");
    let output = run(command
        .env("WILDSIDE_CMDS_INGEST_OSM_PBF", osm_pbf.as_std_path())
        .env(
            "WILDSIDE_CMDS_INGEST_WIKIDATA_DUMP",
            wikidata_dump.as_std_path(),
        )
        .arg("ingest"));

    assert_failed(&output);
    let message = stderr(&output);
    assert!(
        message.contains("missing.osm.pbf"),
        "the configured OSM path should reach validation, got: {message}"
    );
    assert!(
        message.contains("does not exist or is not a file"),
        "the resolved path should fail source validation, got: {message}"
    );
}

#[cfg(feature = "store-sqlite")]
#[test]
fn ingest_without_configuration_reports_documented_hint() {
    let (_dir, mut command) = isolated_command();
    let output = run(command.arg("ingest"));

    assert_failed(&output);
    let message = stderr(&output);
    assert!(
        message.contains("missing osm-pbf"),
        "stderr should name the first missing setting, got: {message}"
    );
    assert!(
        message.contains("WILDSIDE_CMDS_INGEST_OSM_PBF"),
        "stderr should advertise the documented environment variable, got: {message}"
    );
}
