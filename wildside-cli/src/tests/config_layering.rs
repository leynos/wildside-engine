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

/// Which subcommand contract a case probes.
#[derive(Debug, Clone, Copy)]
enum SubcommandProbe {
    Solve,
    Ingest,
}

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

fn write_config(root: &Utf8Path, body: &str) {
    write_utf8(&root.join(".wildside.toml"), body);
}

/// The values one layer case supplies and which of the optional layers exist.
struct LayerValues {
    file: Utf8PathBuf,
    extra: Utf8PathBuf,
    environment: Utf8PathBuf,
    cli: Utf8PathBuf,
    environment_present: bool,
    cli_present: bool,
}

impl LayerValues {
    fn new(root: &Utf8Path, environment_present: bool, cli_present: bool) -> Self {
        Self {
            file: root.join("file-value"),
            extra: root.join("file-extra"),
            environment: root.join("environment-value"),
            cli: root.join("cli-value"),
            environment_present,
            cli_present,
        }
    }

    /// Return the highest-precedence supplied layer.
    fn expected(&self) -> &Utf8Path {
        if self.cli_present {
            self.cli.as_path()
        } else if self.environment_present {
            self.environment.as_path()
        } else {
            self.file.as_path()
        }
    }
}

/// Build the isolated environment, optionally adding the documented variable.
fn environment_with(root: &Utf8Path, variable: &str, value: &Utf8Path, present: bool) -> MapEnv {
    let environment = isolated_environment(root);
    if present {
        environment.with_var(variable, value.as_str())
    } else {
        environment
    }
}

/// Assert a merged subcommand's primary and lower-layer fields.
struct LayerAssertion<'a> {
    actual: Option<&'a Utf8Path>,
    extra: Option<&'a Utf8Path>,
    layers: &'a LayerValues,
    label: &'a str,
}

impl LayerAssertion<'_> {
    fn check(&self) {
        assert_eq!(
            self.actual,
            Some(self.layers.expected()),
            "{} field should follow defaults < file < environment < CLI",
            self.label
        );
        assert_eq!(
            self.extra,
            Some(self.layers.extra.as_path()),
            "{} should retain the lower-layer extra field",
            self.label
        );
    }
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
#[case::solve_file_only(SubcommandProbe::Solve, false, false)]
#[case::solve_environment_over_file(SubcommandProbe::Solve, true, false)]
#[case::solve_cli_over_file(SubcommandProbe::Solve, false, true)]
#[case::solve_cli_over_environment(SubcommandProbe::Solve, true, true)]
#[case::ingest_file_only(SubcommandProbe::Ingest, false, false)]
#[case::ingest_environment_over_file(SubcommandProbe::Ingest, true, false)]
#[case::ingest_cli_over_file(SubcommandProbe::Ingest, false, true)]
#[case::ingest_cli_over_environment(SubcommandProbe::Ingest, true, true)]
fn subcommand_layers_file_environment_and_cli(
    #[case] probe: SubcommandProbe,
    #[case] environment_present: bool,
    #[case] cli_present: bool,
) -> Result<(), CliError> {
    let (_dir, root) = workspace();
    let layers = LayerValues::new(&root, environment_present, cli_present);
    match probe {
        SubcommandProbe::Solve => {
            write_config(
                &root,
                &format!(
                    "[cmds.solve]\nrequest_path = {:?}\nartefacts_dir = {:?}\n",
                    layers.file, layers.extra
                ),
            );
            let environment = environment_with(
                &root,
                "WILDSIDE_CMDS_SOLVE_REQUEST_PATH",
                &layers.environment,
                layers.environment_present,
            );
            let cli = SolveArgs {
                request_path: layers.cli_present.then(|| layers.cli.clone()),
                ..SolveArgs::default()
            };
            let merged = cli.load_and_merge_with_env(Arc::new(environment))?;
            LayerAssertion {
                actual: merged.request_path.as_deref(),
                extra: merged.artefacts_dir.as_deref(),
                layers: &layers,
                label: "solve",
            }
            .check();
        }
        SubcommandProbe::Ingest => {
            write_config(
                &root,
                &format!(
                    "[cmds.ingest]\nosm_pbf = {:?}\noutput_dir = {:?}\n",
                    layers.file, layers.extra
                ),
            );
            let environment = environment_with(
                &root,
                "WILDSIDE_CMDS_INGEST_OSM_PBF",
                &layers.environment,
                layers.environment_present,
            );
            let cli = IngestArgs {
                osm_pbf: layers.cli_present.then(|| layers.cli.clone()),
                ..IngestArgs::default()
            };
            let merged = cli.load_and_merge_with_env(Arc::new(environment))?;
            LayerAssertion {
                actual: merged.osm_pbf.as_deref(),
                extra: merged.output_dir.as_deref(),
                layers: &layers,
                label: "ingest",
            }
            .check();
        }
    }
    Ok(())
}

#[rstest]
#[case::solve_documented(SubcommandProbe::Solve, "WILDSIDE_CMDS_SOLVE_REQUEST_PATH", true)]
#[case::solve_package_name_control(
    SubcommandProbe::Solve,
    "WILDSIDE_CMDS_WILDSIDE_CLI_REQUEST_PATH",
    false
)]
#[case::ingest_documented(SubcommandProbe::Ingest, "WILDSIDE_CMDS_INGEST_OSM_PBF", true)]
#[case::ingest_package_name_control(
    SubcommandProbe::Ingest,
    "WILDSIDE_CMDS_WILDSIDE_CLI_OSM_PBF",
    false
)]
fn subcommands_read_documented_environment_names(
    #[case] probe: SubcommandProbe,
    #[case] variable: &str,
    #[case] should_read: bool,
) -> Result<(), CliError> {
    let (_dir, root) = workspace();
    match probe {
        SubcommandProbe::Solve => {
            let request = root.join("request.json");
            assert_environment_name_contract::<SolveArgs>(
                variable,
                should_read,
                isolated_environment(&root).with_var(variable, request.as_str()),
                |merged| merged.request_path.is_some(),
            )
        }
        SubcommandProbe::Ingest => {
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
#[case::solve_own_section(SubcommandProbe::Solve, true)]
#[case::solve_foreign_section_only(SubcommandProbe::Solve, false)]
#[case::ingest_own_section(SubcommandProbe::Ingest, true)]
#[case::ingest_foreign_section_only(SubcommandProbe::Ingest, false)]
fn subcommand_reads_only_its_own_file_section(
    #[case] probe: SubcommandProbe,
    #[case] own_section_present: bool,
) -> Result<(), CliError> {
    let (_dir, root) = workspace();
    let own_value = root.join("own-value");
    let foreign_value = root.join("foreign-value");
    let (own_name, own_field, foreign_name, foreign_field) = match probe {
        SubcommandProbe::Solve => ("solve", "request_path", "ingest", "osm_pbf"),
        SubcommandProbe::Ingest => ("ingest", "osm_pbf", "solve", "request_path"),
    };
    let mut body = String::new();
    if own_section_present {
        body.push_str(&format!("[cmds.{own_name}]\n{own_field} = {own_value:?}\n"));
    }
    body.push_str(&format!(
        "[cmds.{foreign_name}]\n{foreign_field} = {foreign_value:?}\n"
    ));
    write_config(&root, &body);

    match probe {
        SubcommandProbe::Solve => {
            let merged = SolveArgs::default()
                .load_and_merge_with_env(Arc::new(isolated_environment(&root)))?;
            if own_section_present {
                assert_eq!(
                    merged.request_path.as_deref(),
                    Some(own_value.as_path()),
                    "the solve section should supply request_path"
                );
            } else {
                assert!(
                    merged.request_path.is_none(),
                    "a foreign [cmds.ingest] section must not populate solve"
                );
            }
        }
        SubcommandProbe::Ingest => {
            let merged = IngestArgs::default()
                .load_and_merge_with_env(Arc::new(isolated_environment(&root)))?;
            if own_section_present {
                assert_eq!(
                    merged.osm_pbf.as_deref(),
                    Some(own_value.as_path()),
                    "the ingest section should supply osm_pbf"
                );
            } else {
                assert!(
                    merged.osm_pbf.is_none(),
                    "a foreign [cmds.solve] section must not populate ingest"
                );
            }
        }
    }
    Ok(())
}

#[rstest]
fn later_file_candidate_overrides_earlier_candidate() -> Result<(), CliError> {
    let (_dir, root) = workspace();
    let home = root.join("home");
    let project = root.join("project");
    let xdg = root.join("xdg");
    for directory in [&home, &project, &xdg] {
        wildside_fs::create_dir_all(directory).expect("create configuration directory");
    }
    let home_value = root.join("home-request.json");
    let project_value = root.join("project-request.json");
    write_utf8(
        &home.join(".wildside.toml"),
        format!("[cmds.solve]\nrequest_path = {home_value:?}\n"),
    );
    write_utf8(
        &project.join(".wildside.toml"),
        format!("[cmds.solve]\nrequest_path = {project_value:?}\n"),
    );
    let environment = MapEnv::new()
        .with_current_dir(project.as_std_path())
        .with_var("HOME", home.as_str())
        .with_var("XDG_CONFIG_HOME", xdg.as_str())
        .with_var("XDG_CONFIG_DIRS", xdg.as_str());

    let merged = SolveArgs::default().load_and_merge_with_env(Arc::new(environment))?;
    assert_eq!(
        merged.request_path.as_deref(),
        Some(project_value.as_path()),
        "the later local candidate should override the earlier home candidate"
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
