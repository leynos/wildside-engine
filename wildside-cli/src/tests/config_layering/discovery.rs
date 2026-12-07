//! Discovery candidate selection, `extends`, and application error paths.
//!
//! The cases pin the selected candidate order, the first-XDG-base rule, the
//! relative-home rule, inheritance and its depth bound, and the empty and
//! malformed-file outcomes.

use super::{discovery_layout, isolated_environment, workspace, write_config};
use crate::tests::helpers::write_utf8;
use crate::{ARG_SOLVE_REQUEST, CliError, ENV_SOLVE_REQUEST, SolveArgs, SolveConfig};
use ortho_config::{MapEnv, SubcmdConfigMerge};
use rstest::rstest;
use std::sync::Arc;

#[rstest]
fn later_file_candidate_overrides_earlier_candidate() -> Result<(), CliError> {
    let (_dir, root) = workspace();
    let layout = discovery_layout(&root);
    let home_value = root.join("home-request.json");
    let project_value = root.join("project-request.json");
    write_utf8(
        &layout.home.join(".wildside.toml"),
        format!("[cmds.solve]\nrequest_path = {home_value:?}\n"),
    );
    write_utf8(
        &layout.project.join(".wildside.toml"),
        format!("[cmds.solve]\nrequest_path = {project_value:?}\n"),
    );

    let merged = SolveArgs::default().load_and_merge_with_env(Arc::new(layout.environment()))?;
    assert_eq!(
        merged.request_path.as_deref(),
        Some(project_value.as_path()),
        "the later local candidate should override the earlier home candidate"
    );
    Ok(())
}

#[rstest]
fn xdg_candidates_use_the_first_existing_base() -> Result<(), CliError> {
    let (_dir, root) = workspace();
    let layout = discovery_layout(&root);
    for base in [&layout.xdg_home, &layout.xdg_dirs] {
        wildside_fs::create_dir_all(base.join("wildside")).expect("create prefix directory");
    }
    let home_value = root.join("xdg-home-request.json");
    let dirs_value = root.join("xdg-dirs-request.json");
    write_utf8(
        &layout.xdg_home.join("wildside/config.toml"),
        format!("[cmds.solve]\nrequest_path = {home_value:?}\n"),
    );
    write_utf8(
        &layout.xdg_dirs.join("wildside/config.toml"),
        format!("[cmds.solve]\nrequest_path = {dirs_value:?}\n"),
    );

    let merged = SolveArgs::default().load_and_merge_with_env(Arc::new(layout.environment()))?;
    assert_eq!(
        merged.request_path.as_deref(),
        Some(home_value.as_path()),
        "only the first existing XDG base should contribute"
    );
    Ok(())
}

#[rstest]
fn relative_home_contributes_no_candidate() -> Result<(), CliError> {
    let (_dir, root) = workspace();
    let project = root.join("project");
    let xdg = root.join("xdg");
    for directory in [&project, &xdg] {
        wildside_fs::create_dir_all(directory).expect("create configuration directory");
    }
    let environment = MapEnv::new()
        .with_current_dir(project.as_std_path())
        .with_var("HOME", "relative-home")
        .with_var("XDG_CONFIG_HOME", xdg.as_str())
        .with_var("XDG_CONFIG_DIRS", xdg.as_str());

    let merged = SolveArgs::default().load_and_merge_with_env(Arc::new(environment))?;
    assert!(
        merged.request_path.is_none(),
        "a relative HOME must not contribute a discovery candidate"
    );
    Ok(())
}

#[rstest]
fn extends_merges_the_parent_before_the_child() -> Result<(), CliError> {
    let (_dir, root) = workspace();
    let parent_value = root.join("parent-request.json");
    let child_artefacts = root.join("child-artefacts");
    write_utf8(
        &root.join("base.toml"),
        format!("[cmds.solve]\nrequest_path = {parent_value:?}\n"),
    );
    write_utf8(
        &root.join(".wildside.toml"),
        format!("extends = \"base.toml\"\n[cmds.solve]\nartefacts_dir = {child_artefacts:?}\n"),
    );

    let merged =
        SolveArgs::default().load_and_merge_with_env(Arc::new(isolated_environment(&root)))?;
    assert_eq!(
        merged.request_path.as_deref(),
        Some(parent_value.as_path()),
        "the parent file should supply request_path"
    );
    assert_eq!(
        merged.artefacts_dir.as_deref(),
        Some(child_artefacts.as_path()),
        "the child file should supply artefacts_dir"
    );
    Ok(())
}

#[rstest]
fn extends_depth_limit_is_reported() {
    let (_dir, root) = workspace();
    let chain = root.join("chain");
    wildside_fs::create_dir_all(&chain).expect("create chain directory");
    write_utf8(
        &chain.join("00.toml"),
        "[cmds.solve]\nrequest_path = \"root\"\n",
    );
    for index in 1..64 {
        let parent = format!("{:02}.toml", index - 1);
        write_utf8(
            &chain.join(format!("{:02}.toml", index)),
            format!("extends = {parent:?}\n"),
        );
    }
    write_utf8(
        &root.join(".wildside.toml"),
        "extends = \"chain/63.toml\"\n",
    );

    let err = SolveArgs::default()
        .load_and_merge_with_env(Arc::new(isolated_environment(&root)))
        .expect_err("a 65-file chain should exceed the depth limit");
    let message = err.to_string();
    assert!(
        message.contains("maximum depth of 64 files"),
        "expected the depth diagnostic, got: {message}"
    );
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
    write_config(&root, "not valid toml [");

    let err = SolveArgs::default()
        .load_and_merge_with_env(Arc::new(isolated_environment(&root)))
        .map_err(CliError::Configuration)
        .expect_err("malformed configuration should fail");
    assert!(
        matches!(err, CliError::Configuration(_)),
        "expected a configuration error, found {err:?}"
    );
}
