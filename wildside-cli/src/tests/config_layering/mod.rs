//! Loader-boundary tests for OrthoConfig layering, discovery, and naming.
//!
//! These tests drive the derive-generated subcommand loader with an injected
//! [`MapEnv`] and a temporary working directory. They deliberately avoid the
//! private `merge_layers` helper, which re-implements precedence and cannot
//! catch a discovery or environment-naming regression.
//!
//! [`layers`] covers the file, environment, and CLI precedence tiers and the
//! documented namespaces. [`discovery`] covers candidate selection, `extends`
//! inheritance, and the application-level error paths.

use super::helpers::write_utf8;
use crate::CliError;
use camino::{Utf8Path, Utf8PathBuf};
use ortho_config::{MapEnv, SubcmdConfigMerge};
use std::sync::Arc;
use tempfile::TempDir;

mod discovery;
mod layers;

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

/// The home, project, and XDG directories one discovery case starts from.
struct DiscoveryLayout {
    home: Utf8PathBuf,
    project: Utf8PathBuf,
    xdg_home: Utf8PathBuf,
    xdg_dirs: Utf8PathBuf,
}

fn discovery_layout(root: &Utf8Path) -> DiscoveryLayout {
    let layout = DiscoveryLayout {
        home: root.join("home"),
        project: root.join("project"),
        xdg_home: root.join("xdg-home"),
        xdg_dirs: root.join("xdg-dirs"),
    };
    for directory in [
        &layout.home,
        &layout.project,
        &layout.xdg_home,
        &layout.xdg_dirs,
    ] {
        wildside_fs::create_dir_all(directory).expect("create configuration directory");
    }
    layout
}

impl DiscoveryLayout {
    fn environment(&self) -> MapEnv {
        MapEnv::new()
            .with_current_dir(self.project.as_std_path())
            .with_var("HOME", self.home.as_str())
            .with_var("XDG_CONFIG_HOME", self.xdg_home.as_str())
            .with_var("XDG_CONFIG_DIRS", self.xdg_dirs.as_str())
    }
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
