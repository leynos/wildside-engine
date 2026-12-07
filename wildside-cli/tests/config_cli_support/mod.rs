//! Shared helpers for the `wildside` binary configuration tests.
//!
//! The helpers build isolated child commands, write fixtures through
//! capability handles, and assert the shared configuration diagnostics.

#[cfg(feature = "store-sqlite")]
use base64::{Engine as _, engine::general_purpose};
use camino::{Utf8Path, Utf8PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;
use wildside_fs::open_dir_and_file;

const BIN: &str = env!("CARGO_BIN_EXE_wildside");

/// Build a child command whose configuration search is confined to a fresh
/// temporary directory.
pub(super) fn command_in(dir: &TempDir) -> Command {
    let mut command = Command::new(BIN);
    command
        .current_dir(dir.path())
        .env_clear()
        .env("HOME", dir.path())
        .env("XDG_CONFIG_HOME", dir.path())
        .env("XDG_CONFIG_DIRS", dir.path());
    command
}

pub(super) fn isolated_command() -> (TempDir, Command) {
    let dir = TempDir::new().expect("tempdir");
    let command = command_in(&dir);
    (dir, command)
}

pub(super) fn workspace_path(dir: &TempDir) -> Utf8PathBuf {
    Utf8PathBuf::from_path_buf(dir.path().to_path_buf()).expect("utf-8 temp path")
}

pub(super) fn write_file(path: &Utf8Path, contents: &str) {
    let (parent, name) = open_dir_and_file(path).expect("open temporary directory");
    parent
        .write(name.as_str(), contents.as_bytes())
        .expect("write configuration file");
}

#[cfg(feature = "store-sqlite")]
fn write_bytes(path: &Utf8Path, contents: &[u8]) {
    let (parent, name) = open_dir_and_file(path).expect("open temporary directory");
    parent
        .write(name.as_str(), contents)
        .expect("write binary file");
}

#[cfg(feature = "store-sqlite")]
fn read_text(path: &Utf8Path) -> String {
    let (parent, name) = open_dir_and_file(path).expect("open fixture directory");
    parent
        .read_to_string(name.as_str())
        .expect("read fixture file")
}

#[cfg(feature = "store-sqlite")]
pub(super) fn decode_pbf_fixture(root: &Utf8Path, stem: &str) -> Utf8PathBuf {
    let fixture = Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../wildside-data/tests/fixtures")
        .join(format!("{stem}.osm.pbf.b64"));
    let cleaned: String = read_text(&fixture)
        .chars()
        .filter(|character| !character.is_ascii_whitespace())
        .collect();
    let decoded = general_purpose::STANDARD
        .decode(cleaned.as_bytes())
        .expect("decode base64 PBF fixture");
    let output = root.join(format!("{stem}.osm.pbf"));
    write_bytes(&output, &decoded);
    output
}

#[cfg(feature = "store-sqlite")]
pub(super) fn write_wikidata_dump(root: &Utf8Path) -> Utf8PathBuf {
    let path = root.join("wikidata.json");
    let payload = r#"[
{"id":"Q64","claims":{"P1435":[{"mainsnak":{"snaktype":"value","datavalue":{"type":"wikibase-entityid","value":{"id":"Q9259"}}}}]}},
{"id":"Q42","claims":{}}
]"#;
    write_file(&path, payload);
    path
}

pub(super) fn run(command: &mut Command) -> Output {
    command.output().expect("run wildside")
}

pub(super) fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

pub(super) fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

pub(super) fn assert_failed(output: &Output) {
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

/// Run `wildside` with `arguments` and assert the missing-setting diagnostic
/// names both the setting and its documented environment variable.
pub(super) fn assert_missing_setting(arguments: &[&str], setting: &str, environment: &str) {
    let (_dir, mut command) = isolated_command();
    let output = run(command.args(arguments));

    assert_failed(&output);
    let message = stderr(&output);
    assert!(
        message.contains(setting),
        "stderr should name the missing setting {setting}, got: {message}"
    );
    assert!(
        message.contains(environment),
        "stderr should advertise {environment}, got: {message}"
    );
}

/// Run `solve` with a configuration prepared from `prepare` and assert that it
/// fails with a configuration error on stderr and nothing on stdout.
pub(super) fn assert_configuration_failure(prepare: impl FnOnce(&Utf8Path)) {
    let (dir, mut command) = isolated_command();
    let root = workspace_path(&dir);
    prepare(&root);

    let output = run(command.arg("solve"));
    assert_failed(&output);
    let message = stderr(&output);
    assert!(
        message.contains("failed to load configuration"),
        "stderr should report the configuration failure, got: {message}"
    );
}
