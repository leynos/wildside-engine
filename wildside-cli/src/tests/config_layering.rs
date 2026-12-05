//! Loader-boundary tests for OrthoConfig layering, discovery, and naming.
//!
//! These tests drive the derive-generated subcommand loader with an injected
//! [`MapEnv`] and a temporary working directory. They deliberately avoid the
//! private `merge_layers` helper, which re-implements precedence and cannot
//! catch a discovery or environment-naming regression.

use super::helpers::write_utf8;
use super::*;
use camino::{Utf8Path, Utf8PathBuf};
use ortho_config::{MapEnv, SubcmdConfigMerge};
use rstest::rstest;
use std::sync::Arc;
use tempfile::TempDir;

/// Create a temporary workspace and return its UTF-8 path plus the guard that
/// keeps the directory alive.
fn workspace() -> (TempDir, Utf8PathBuf) {
    let dir = TempDir::new().expect("tempdir");
    let root = Utf8PathBuf::from_path_buf(dir.path().to_path_buf()).expect("utf-8 workspace path");
    (dir, root)
}

/// Build an injected environment that cannot fall through to host configuration
/// directories: the working directory, home, and XDG bases all point at the
/// temporary workspace.
fn isolated_environment(root: &Utf8Path) -> MapEnv {
    MapEnv::new()
        .with_current_dir(root.as_std_path())
        .with_var("HOME", root.as_str())
        .with_var("XDG_CONFIG_HOME", root.as_str())
        .with_var("XDG_CONFIG_DIRS", root.as_str())
}

/// Merge a subcommand through the real loader and assert whether the injected
/// environment name populated `is_set`.
fn assert_environment_name_contract<T>(
    variable: &str,
    should_read: bool,
    environment: MapEnv,
    is_set: impl FnOnce(&T) -> bool,
) -> Result<(), CliError>
where
    T: SubcmdConfigMerge + serde::Serialize + Default + ortho_config::RequiredConfigSchema,
{
    let merged = T::default().load_and_merge_with_env(Arc::new(environment))?;
    assert_eq!(
        is_set(&merged),
        should_read,
        "environment name {variable} should be read={should_read}"
    );
    Ok(())
}

#[rstest]
#[case::file_only(false, false)]
#[case::environment_over_file(true, false)]
#[case::cli_over_file(false, true)]
#[case::cli_over_environment(true, true)]
fn solve_layers_file_environment_and_cli(
    #[case] environment_present: bool,
    #[case] cli_present: bool,
) -> Result<(), CliError> {
    let (_dir, root) = workspace();
    let file_request = root.join("file-request.json");
    let file_artefacts = root.join("file-artefacts");
    let environment_request = root.join("environment-request.json");
    let cli_request = root.join("cli-request.json");
    write_utf8(
        &root.join(".wildside.toml"),
        format!(
            "[cmds.solve]\nrequest_path = {file_request:?}\nartefacts_dir = {file_artefacts:?}\n"
        ),
    );

    let mut environment = isolated_environment(&root);
    if environment_present {
        environment = environment.with_var(
            "WILDSIDE_CMDS_SOLVE_REQUEST_PATH",
            environment_request.as_str(),
        );
    }
    let cli = SolveArgs {
        request_path: cli_present.then(|| cli_request.clone()),
        ..SolveArgs::default()
    };

    let merged = cli.load_and_merge_with_env(Arc::new(environment))?;
    let expected = if cli_present {
        &cli_request
    } else if environment_present {
        &environment_request
    } else {
        &file_request
    };
    assert_eq!(
        merged.request_path.as_deref(),
        Some(expected.as_path()),
        "request_path should follow defaults < file < environment < CLI"
    );
    assert_eq!(
        merged.artefacts_dir.as_deref(),
        Some(file_artefacts.as_path()),
        "a lower layer should still supply a key no higher layer overrides"
    );
    Ok(())
}

/// Which subcommand's environment namespace a case probes.
#[derive(Debug, Clone, Copy)]
enum EnvironmentProbe {
    Solve,
    Ingest,
}

#[rstest]
#[case::solve_documented(EnvironmentProbe::Solve, "WILDSIDE_CMDS_SOLVE_REQUEST_PATH", true)]
#[case::solve_package_name_control(
    EnvironmentProbe::Solve,
    "WILDSIDE_CMDS_WILDSIDE_CLI_REQUEST_PATH",
    false
)]
#[case::ingest_documented(EnvironmentProbe::Ingest, "WILDSIDE_CMDS_INGEST_OSM_PBF", true)]
#[case::ingest_package_name_control(
    EnvironmentProbe::Ingest,
    "WILDSIDE_CMDS_WILDSIDE_CLI_OSM_PBF",
    false
)]
fn subcommands_read_documented_environment_names(
    #[case] probe: EnvironmentProbe,
    #[case] variable: &str,
    #[case] should_read: bool,
) -> Result<(), CliError> {
    let (_dir, root) = workspace();
    match probe {
        EnvironmentProbe::Solve => {
            let request = root.join("request.json");
            assert_environment_name_contract::<SolveArgs>(
                variable,
                should_read,
                isolated_environment(&root).with_var(variable, request.as_str()),
                |merged| merged.request_path.is_some(),
            )
        }
        EnvironmentProbe::Ingest => {
            let osm_pbf = root.join("planet.osm.pbf");
            assert_environment_name_contract::<IngestArgs>(
                variable,
                should_read,
                isolated_environment(&root).with_var(variable, osm_pbf.as_str()),
                |merged| merged.osm_pbf.is_some(),
            )
        }
    }
}

#[rstest]
fn solve_reads_only_its_own_file_section() -> Result<(), CliError> {
    let (_dir, root) = workspace();
    let solve_request = root.join("solve-request.json");
    let other_request = root.join("other-request.json");
    write_utf8(
        &root.join(".wildside.toml"),
        format!(
            "[cmds.other]\nrequest_path = {other_request:?}\n\
             [cmds.solve]\nrequest_path = {solve_request:?}\n"
        ),
    );

    let merged =
        SolveArgs::default().load_and_merge_with_env(Arc::new(isolated_environment(&root)))?;
    assert_eq!(
        merged.request_path.as_deref(),
        Some(solve_request.as_path()),
        "the solve section should supply request_path and the foreign section should not"
    );
    Ok(())
}

#[rstest]
fn solve_ignores_foreign_file_sections() -> Result<(), CliError> {
    let (_dir, root) = workspace();
    let other_request = root.join("other-request.json");
    write_utf8(
        &root.join(".wildside.toml"),
        format!("[cmds.other]\nrequest_path = {other_request:?}\n"),
    );

    let merged =
        SolveArgs::default().load_and_merge_with_env(Arc::new(isolated_environment(&root)))?;
    assert!(
        merged.request_path.is_none(),
        "a foreign cmds section must not populate solve settings"
    );
    Ok(())
}

#[rstest]
fn empty_layers_leave_required_values_to_application_validation() -> Result<(), CliError> {
    let (_dir, root) = workspace();
    let merged =
        SolveArgs::default().load_and_merge_with_env(Arc::new(isolated_environment(&root)))?;
    assert!(
        merged.request_path.is_none(),
        "an empty merge should leave the optional request_path unset"
    );

    let err = SolveConfig::try_from(merged).expect_err("request must still be required");
    match err {
        CliError::MissingArgument { field, env } => {
            assert_eq!(field, ARG_SOLVE_REQUEST, "missing field should be named");
            assert_eq!(env, ENV_SOLVE_REQUEST, "environment hint should be named");
        }
        other => panic!("expected MissingArgument, found {other:?}"),
    }
    Ok(())
}

#[rstest]
fn malformed_file_surfaces_as_configuration_error() {
    let (_dir, root) = workspace();
    write_utf8(&root.join(".wildside.toml"), "not valid toml [");

    let err = SolveArgs::default()
        .load_and_merge_with_env(Arc::new(isolated_environment(&root)))
        .map_err(CliError::Configuration)
        .expect_err("malformed configuration should fail");
    assert!(
        matches!(err, CliError::Configuration(_)),
        "expected a configuration error, found {err:?}"
    );
}
