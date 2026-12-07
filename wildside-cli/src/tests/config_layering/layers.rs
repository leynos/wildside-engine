//! Layer precedence, environment names, and file-section selection.
//!
//! Every case drives the real derive-generated loader, so a regression in the
//! namespace or in the file/environment/CLI ordering fails here.

use super::{
    LayerAssertion, LayerValues, SubcommandProbe, assert_environment_name_contract,
    environment_with, isolated_environment, workspace, write_config,
};
use crate::{CliError, IngestArgs, SolveArgs};
use ortho_config::SubcmdConfigMerge;
use rstest::rstest;
use std::sync::Arc;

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
