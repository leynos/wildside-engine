//! End-to-end configuration contract tests for the `wildside` binary.
//!
//! Every child process runs with a cleared environment and an isolated home,
//! so host configuration cannot affect the result and the parent process is
//! never mutated. The assertions cover the documented environment names, the
//! layering contract, and the exit-status and stream separation.

mod config_cli_support;

use config_cli_support::*;

#[test]
fn missing_request_reports_documented_hint() {
    assert_missing_setting(
        &["solve"],
        "missing request",
        "WILDSIDE_CMDS_SOLVE_REQUEST_PATH",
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
    assert_configuration_failure(|root| {
        write_file(&root.join(".wildside.toml"), "not valid toml [");
    });
}

#[test]
fn valid_configuration_file_reaches_source_validation() {
    let (dir, mut command) = isolated_command();
    let root = workspace_path(&dir);
    let request = root.join("request.json");
    write_file(
        &root.join(".wildside.toml"),
        &format!("[cmds.solve]\nrequest_path = {request:?}\n"),
    );

    let output = run(command.arg("solve"));
    assert_failed(&output);
    let message = stderr(&output);
    assert!(
        message.contains("request.json"),
        "the configured path should reach validation, got: {message}"
    );
    assert!(
        message.contains("does not exist or is not a file"),
        "the configured path should fail source validation, got: {message}"
    );
    assert!(
        !message.contains("failed to load configuration"),
        "a valid file must not produce a configuration error, got: {message}"
    );
}

#[test]
fn unknown_subcommand_fails_on_stderr() {
    let (_dir, mut command) = isolated_command();
    let output = run(command.arg("unknown"));

    assert_failed(&output);
    let message = stderr(&output);
    assert!(
        message.contains("unrecognized subcommand"),
        "stderr should report the unknown subcommand, got: {message}"
    );
}

#[test]
fn invalid_configuration_value_fails_without_stdout() {
    assert_configuration_failure(|root| {
        write_file(
            &root.join(".wildside.toml"),
            "[cmds.solve]\nrequest_path = 42\n",
        );
    });
}

#[test]
fn unreadable_configuration_file_fails_without_stdout() {
    assert_configuration_failure(|root| {
        wildside_fs::create_dir_all(root.join(".wildside.toml"))
            .expect("create a directory where the configuration file should be");
    });
}

#[test]
fn relative_home_is_ignored_by_discovery() {
    let (dir, mut command) = isolated_command();
    let root = workspace_path(&dir);
    let relative_home = root.join("relative-home");
    wildside_fs::create_dir_all(&relative_home).expect("create relative home");
    let request = root.join("relative-request.json");
    write_file(
        &relative_home.join(".wildside.toml"),
        &format!("[cmds.solve]\nrequest_path = {request:?}\n"),
    );

    let output = run(command.env("HOME", "relative-home").arg("solve"));
    assert_failed(&output);
    let message = stderr(&output);
    assert!(
        message.contains("missing request"),
        "a relative HOME should be treated as unset, got: {message}"
    );
    assert!(
        !message.contains("relative-request.json"),
        "the relative home file must not be read, got: {message}"
    );

    let output = run(command_in(&dir)
        .env("HOME", relative_home.as_str())
        .arg("solve"));
    assert_failed(&output);
    let message = stderr(&output);
    assert!(
        message.contains("relative-request.json"),
        "an absolute HOME should load the same file, got: {message}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn unreadable_regular_configuration_file_fails() {
    use cap_std::fs::PermissionsExt as _;
    use wildside_fs::open_dir_and_file;

    let (dir, mut command) = isolated_command();
    let root = workspace_path(&dir);
    let config = root.join(".wildside.toml");
    write_file(&config, "[cmds.solve]\nrequest_path = \"blocked\"\n");
    let (config_dir, file_name) = open_dir_and_file(&config).expect("open configuration parent");
    let mut permissions = config_dir
        .metadata(file_name.as_str())
        .expect("read configuration metadata")
        .permissions();
    permissions.set_mode(0o000);
    config_dir
        .set_permissions(file_name.as_str(), permissions)
        .expect("remove read permission");
    if config_dir.open(file_name.as_str()).is_ok() {
        // The process can bypass file permissions (for example, root).
        return;
    }

    let output = run(command.arg("solve"));
    assert_failed(&output);
    let message = stderr(&output);
    assert!(
        message.contains("failed to load configuration"),
        "the permission failure should be a configuration error, got: {message}"
    );
    assert!(
        message.to_lowercase().contains("permission denied"),
        "stderr should distinguish the permission failure, got: {message}"
    );
}

#[cfg(feature = "store-sqlite")]
#[test]
fn ingest_succeeds_with_valid_inputs() {
    let (dir, mut command) = isolated_command();
    let root = workspace_path(&dir);
    let osm_pbf = decode_pbf_fixture(&root, "poi_tags");
    let wikidata_dump = write_wikidata_dump(&root);
    let output_dir = root.join("artefacts");
    let output = run(command
        .arg("ingest")
        .arg("--osm-pbf")
        .arg(osm_pbf.as_std_path())
        .arg("--wikidata-dump")
        .arg(wikidata_dump.as_std_path())
        .arg("--output-dir")
        .arg(output_dir.as_std_path()));

    assert_eq!(
        output.status.code(),
        Some(0),
        "ingest should succeed, stderr: {}",
        stderr(&output)
    );
    assert!(
        stdout(&output).is_empty(),
        "ingest should not write to stdout, got: {}",
        stdout(&output)
    );
    assert!(
        stderr(&output).is_empty(),
        "ingest should not write to stderr, got: {}",
        stderr(&output)
    );
    assert!(
        output_dir.join("pois.db").exists(),
        "ingest should create pois.db"
    );
    assert!(
        output_dir.join("pois.rstar").exists(),
        "ingest should create pois.rstar"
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
    assert_missing_setting(
        &["ingest"],
        "missing osm-pbf",
        "WILDSIDE_CMDS_INGEST_OSM_PBF",
    );
}
