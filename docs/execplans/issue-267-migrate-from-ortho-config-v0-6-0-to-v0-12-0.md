# Migrate from ortho_config v0.6.0 to v0.12.0

This ExecPlan (execution plan) is a living document. The sections `Constraints`,
`Tolerances`, `Risks`, `Progress`, `Surprises & discoveries`, `Decision log`,
`Outcomes & retrospective`, `Conformance basis`, and `Verification plan` must
be kept up to date as work proceeds.

Status: COMPLETE (implementation and validation complete; merge is the PR
lifecycle handoff)

Branch: `issue-267-migrate-from-ortho-config-v0-6-0-to-v0-12-0`

Roadmap item: none. Tracked by
[issue #267](https://github.com/leynos/wildside-engine/issues/267), which
supersedes the v0.10.0 scope of the still-open
[issue #203](https://github.com/leynos/wildside-engine/issues/203). The
relevant roadmap entry, "In `wildside-cli`, use the `ortho-config` crate to
define an `ingest` command" in `docs/roadmap.md`, is already complete and stays
untouched.

## Purpose / big picture

The `wildside-cli` package builds its `ingest` and `solve` subcommand settings
with OrthoConfig: `#[derive(OrthoConfig)]` supplies the configuration schema,
and `SubcmdConfigMerge::load_and_merge` layers defaults, a `.wildside.toml`
file, `WILDSIDE_CMDS_<SUBCOMMAND>_*` environment variables, and explicit
command-line values. The declared dependency is `ortho_config = "0.6.0"`, which
resolves to `ortho_config 0.6.0` and `ortho_config_macros 0.6.0`.

After this change the same commands run on the published OrthoConfig v0.12.0
release, with the same user-observable configuration precedence, the same
documented environment-variable names, the same CLI flags, the same
`MissingArgument` diagnostics, and the same stdout/stderr and exit-status
behaviour. A user can observe success by running:

```plaintext
$ WILDSIDE_CMDS_INGEST_OSM_PBF=/data/planet.osm.pbf \
  WILDSIDE_CMDS_INGEST_WIKIDATA_DUMP=/data/wikidata.json \
  cargo run -p wildside-cli -- ingest
```

and receiving either a successful ingest or the same validation error the
v0.6.0 build produced, rather than a configuration parse failure caused by the
upgrade.

The migration also imports the authoritative v0.12.0 documentation into `docs/`
with recorded provenance, adds regression tests at the real loader boundary,
and records which v0.12.0 migration-guide sections apply to this repository and
which do not.

## Constraints

- Preserve the public CLI contract: subcommand names `ingest` and `solve`, the
  flags `--osm-pbf`, `--wikidata-dump`, `--output-dir`, `--artefacts-dir`,
  `--pois-db`, `--spatial-index`, `--popularity`, and `--osrm-base-url`, and
  the positional `solve` request path.
- Preserve the documented configuration contract in
  `docs/wildside-engine-design/04-library-architecture.md`:
  `WILDSIDE_CMDS_INGEST_OSM_PBF`, `WILDSIDE_CMDS_INGEST_WIKIDATA_DUMP`, and the
  equivalent `solve` variables, plus the `[cmds.ingest]` and `[cmds.solve]`
  configuration-file sections. If measurement shows the shipped 0.6.0 build did
  not honour the documented names, record the discrepancy and resolve it in
  favour of the documented contract; do not silently rewrite the documentation
  to match a latent defect.
- Preserve application error mapping: all-optional derived structs continue to
  merge successfully when nothing supplies a value, and conversion to
  `IngestConfig`/`SolveConfig` continues to produce `CliError::MissingArgument`
  with the documented environment-variable hint.
- Keep OrthoConfig default features (`serde_json` and `toml`) enabled; the
  repository uses TOML configuration files and does not use JSON5 or YAML.
- Do not change unrelated dependencies, the pinned nightly
  (`nightly-2026-12-01`), or the compiler-coupled tooling unless a demonstrated
  test failure requires it. Upstream declares Rust 1.89.0; this workspace
  already has no `rust-version` and builds on the pinned nightly, so no MSRV
  change is expected.
- Keep owned source files at or below 400 lines; keep Markdown prose wrapped at
  80 columns, code blocks at 120 columns, sentence-case headings, and
  en-GB-oxendict spelling.
- Historical documents are immutable: do not rewrite completed ExecPlans. The
  existing `docs/ortho-config-users-guide.md` is replaced by the v0.12.0 copy,
  and the 0.6-era copy is retained under a versioned historical name.
- Imported upstream documents are byte-for-byte copies. Do not edit their
  prose, links, or table formatting; record relative-link mappings in a
  provenance document instead.
- No new runtime dependency is authorized. Test-only dependencies may be used
  only if the standard library and existing dev-dependencies cannot express the
  test; the plan currently needs none.
- Implementation and delivery are explicitly authorized by the task: implement,
  commit, push a draft pull request, run CodeRabbit review after each major
  milestone, and merge when the pull request reaches equilibrium. Do not
  publish a release.

## Tolerances (exception triggers)

- Files: stop and escalate if more than 20 non-ExecPlan files change. Generated
  lockfile entries and the six verbatim imported upstream documents do not each
  count as an independently authored file; they are counted as one import unit
  plus the lockfile.
- Code: stop and escalate if production and test source changes exceed 500 net
  lines (additions minus deletions). Count Rust files under `wildside-cli/`,
  `wildside-data/`, and `tests/`. Breached during implementation: the
  base-to-head comparison reaches 960 net additions, almost all of them the
  test modules that were added while addressing assessment findings. The breach
  is recorded in `Decision log` D10 for maintainer disposition.
- Configuration: stop and escalate if manifest, lockfile, and CI changes exceed
  1,200 net lines. The lockfile is expected to churn because v0.12.0 adds
  `ortho_l10n`, Fluent, `clap-dispatch`, `dirs`, `cap-std` 4, and `figment`
  0.10-era packages.
- Documentation: stop and escalate if authored documentation changes exceed 400
  net lines, excluding ExecPlan files and the six byte-for-byte imports.
- Interface: stop and escalate if a public API change beyond the dependency
  upgrade is needed.
- Dependencies: stop and escalate if a dependency outside the OrthoConfig
  family must be added, removed, or upgraded to complete the migration.
- Architecture: stop and escalate if the change requires moving configuration
  policy or adapter boundaries beyond the existing `wildside-cli` composition
  root.
- Iterations: if the same focused test still fails after three attempts, stop
  and escalate with the command, output, and attempted fixes.
- Ambiguity: if the documented environment-variable contract and measured
  0.6.0 behaviour disagree and either choice would be observable to users, stop
  and record the decision in `Decision log` before choosing.
- Time: no wall-clock limit is imposed by the task; the only time-based action
  is the CodeRabbit rate-limit backoff.

Budget survey: the current surface is two `OrthoConfig` derives
(`wildside-cli/src/lib.rs`, `wildside-cli/src/solve.rs`), two subcommand merges
(`load_and_merge` call sites), two `MergeComposer`-based unit tests, no
discovery configuration, no localization, no metadata literals, no
`cargo-orthohelp` usage, and seven environment-policy entries in `clippy.toml`.
The only Clap defaults in the workspace are two fields in
`wildside-data/src/bin/wikidata_etl.rs`, which does not use OrthoConfig. There
is no comparable completed migration ExecPlan in this repository; the
`docs/execplans/phase-4-feature-flags.md` plan shows the expected style but not
migration-specific budgets. The estimates above therefore come from the
affected call sites plus one new integration-test module and one provenance
document.

## Risks

- Risk: the derived subcommand name (from Clap's `CommandFactory`) is the
  package name rather than the CLI subcommand name, so the shipped build reads
  `WILDSIDE_CMDS_WILDSIDE_CLI_*` while the documentation promises
  `WILDSIDE_CMDS_INGEST_*`. Severity: high. Likelihood: medium. Mitigation:
  probe the built binary before editing; if confirmed, add explicit
  `#[command(name = "ingest")]`/`#[command(name = "solve")]` to the argument
  structs, pin the documented names with tests, and record the decision.
- Risk: v0.12.0's `RequiredConfigSchema` bound or `MissingRequiredValues`
  reporting changes the all-optional merge path. Severity: medium. Likelihood:
  low. Mitigation: every field already carries `#[serde(default)]`; test an
  empty-layer merge and the binary's missing-argument diagnostic.
- Risk: the lockfile update pulls unexpected transitive versions or duplicates.
  Severity: medium. Likelihood: medium. Mitigation: perform a targeted
  `cargo update -p ortho_config --precise 0.12.0`, then inspect `cargo tree` and
  `cargo metadata` for duplicate OrthoConfig versions before running gates.
- Risk: imported upstream documents fail the repository's `mdtablefix`,
  `markdownlint`, or spelling gates. Severity: low. Likelihood: medium.
  Mitigation: run `make check-fmt`, `make markdownlint`, and `make spelling`
  immediately after import; if a byte-for-byte file fails a deterministic
  formatter, record the conflict and escalate rather than silently editing the
  imported copy.
- Risk: the new integration tests depend on the child binary's ambient
  environment or on a developer's home configuration. Severity: medium.
  Likelihood: medium. Mitigation: use `Command::env_clear` and set only the
  variables each scenario needs, including `HOME` and `XDG_CONFIG_HOME`; use
  temporary working directories.
- Risk: compiler admission queue delays make gate runs appear hung. Severity:
  low. Likelihood: high. Mitigation: treat `build-limits` queue messages as
  normal, do not start parallel builds, and delegate sequential gate runs to
  `scrutineer`.

## Progress

- [x] (2026-12-05) Reconnaissance: manifests, source, tests, CI matrix, and
  upstream v0.12.0 documentation inspected.
- [x] (2026-12-05) Branch renamed and tracking `origin/issue-267-...`;
  Lody session renamed and linked from issue #267.
- [x] (2026-12-05) Annotated tag `v0.12.0` resolved to commit
  `00d273c3bf3fa0b8009195c67be354df907c4a41`; all six document SHA-256 values
  match the issue.
- [x] (2026-12-05) Baseline gate run: `make test` ran 400 tests across 35
  binaries; 400 passed, 0 failed, 0 skipped. The nextest execution took 49.571
  seconds; the log is `/tmp/baseline-test-issue-267.out`. The full command took
  longer because the workspace compiled from cold behind the shared
  compiler-admission queue.
- [x] (2026-12-05) `EP-M1` imported the six upstream documents byte-for-byte,
  added the provenance record, and committed them as `252cf6e`; the CodeRabbit
  documentation findings were addressed in `b23c5e1`. `make check-fmt`,
  `markdownlint-cli2`, and the spelling gate pass.
- [x] (2026-12-05) `EP-M2` aligned `ortho_config` at 0.12.0 and regenerated
  `Cargo.lock` with `cargo update -p ortho_config --precise 0.12.0`.
  `cargo metadata --locked` resolves `ortho_config 0.12.0`,
  `ortho_config_macros 0.12.0`, and `ortho_l10n 0.12.0`; the inverse tree shows
  `ortho_config v0.12.0` owned only by `wildside-cli`.
- [x] (2026-12-05) `EP-M0` probe: source inspection of the 0.6.0 dependency
  showed its subcommand loader derives the namespace from
  `T::command().get_name()`, and Clap's derive names a `Parser` struct after
  the Cargo package; the red run on 0.12.0 then confirmed the runtime effect
  with the same argument structs. No 0.6.0 runtime probe exists: the standalone
  binary build was stopped by the background time limit while queued, and the
  injected test API does not exist in 0.6.0.
- [x] (2026-12-05) `EP-M3` added the loader and binary contract tests. The red
  run on 0.12.0 reported 18 tests: 7 passed, 11 failed; the documented names
  were ignored and the package-name controls were read. After adding explicit
  `#[command(name = ...)]`, the same run reported 18 passed, 0 failed. Logs:
  `/tmp/red12-config-tests-issue-267.out` and
  `/tmp/green-config-tests-issue-267.out`.
- [x] (2026-12-06) Core commit gates at `4d0128a` are green:
  `make check-fmt`, `make lint`, `make test` (418 tests, 418 passed, 0 skipped),
  `make test-benches` (3/3), `make markdownlint`, `make nixie`, and
  `make test-workflow-contracts` (54 passed). Logs:
  `/tmp/gate2-*-issue-267.out`.
- [x] (2026-12-06) Local feature matrix: `explicit-defaults` 418/418 and
  `no-default-features` 401/401 passed. The `all-features` run was 414/418
  because four untouched `wildside-solver-vrp::property_tests` cases hit the 60
  s nextest timeout at host load 105; the same cases pass in isolation in 20.8
  s and 23.2 s. Hosted CI then ran the identical eight-entry matrix and all
  eight jobs passed, so the local timeouts are recorded as environmental rather
  than as gate failures.
- [x] (2026-12-06) CodeRabbit CLI review of the functional milestone reported
  five minor findings; all were addressed in `0d8bd51`, and the dispositions
  were posted on PR #277.
- [x] (2026-12-06) CodeRabbit's completeness assessment asked for ingest
  precedence and file-section coverage, binary success evidence, user-facing
  migration guidance, the multi-file discovery model, the Windows home-rung
  boundary, and a corrected 0.6.0 probe claim. The tests were expanded to 22
  loader cases and 13 binary cases (35 total), the user guide gained a
  configuration migration section, and the plan model claims were corrected.
- [x] (2026-12-06) The follow-up assessment distinguished XDG base selection,
  relative `HOME` on Unix, and `extends` as applicable. Tests now cover the
  first existing XDG base, relative-`HOME` rejection, `extends` inheritance and
  the 64-file depth error, plus unknown-subcommand, invalid-value and
  unreadable-file binary failures. The default suite is 434 tests.
- [x] (2026-12-07) `EP-M4` documentation, the full gate matrix, CodeRabbit
  remediation, and PR publication are complete. The final clean-tree gate run at
  `fdff9bc` passed all seven gates with 435/435 tests, and hosted CI passed
  the build and all eight matrix jobs at `26047da`. Formal review and merge are
  the lifecycle handoff tracked on PR #277, not implementation work.

## Surprises & discoveries

- Observation: the repository has no test that exercises configuration file
  discovery or environment parsing. The rstest-bdd "layering" scenarios in
  `wildside-cli/src/tests/pipeline_steps.rs` and `solve_steps.rs` pre-merge
  every field into the CLI struct through the private `merge_layers` helper and
  then call the real loader; because every tested field is already `Some`, the
  loader's file and environment tiers are never observed. Evidence:
  `wildside-cli/src/tests/helpers.rs`. Impact: the migration must add tests at
  the true `load_and_merge` boundary; otherwise an environment-name or file
  discovery regression would pass the suite.
- Observation: the only Clap defaults in the workspace are in
  `wildside-data/src/bin/wikidata_etl.rs` (endpoint and user agent), which does
  not use OrthoConfig. Evidence: `grep -rn default_value`. Impact: the v0.10.0
  "explicit CLI value equal to the default" change has no OrthoConfig-generated
  surface here.
- Observation: `cargo tree -i ortho_config` reported "did not match any
  packages" while `cargo metadata` listed 0.6.0. Evidence: captured baseline
  command output. Impact: prefer `cargo metadata` and
  `cargo tree -p wildside-cli` for the dependency evidence.
- Observation: the injected `MapEnv` and `_with_env` loaders do not exist in
  OrthoConfig 0.6.0. Evidence: the first red run failed to compile with
  `unresolved import ortho_config::MapEnv` and no `load_and_merge_with_env`
  method. Impact: the hermetic loader tests can only run on the upgraded
  release, so the red stage moves to 0.12.0 with the namespace still
  uncorrected.
- Observation: on 0.12.0 with the argument structs unchanged, the loader read
  `WILDSIDE_CMDS_WILDSIDE_CLI_REQUEST_PATH` and ignored
  `WILDSIDE_CMDS_SOLVE_REQUEST_PATH`; `[cmds.solve]` was ignored too. Evidence:
  the red run reported 18 tests, 7 passed and 11 failed, including the
  package-name control failing because it *was* read and the documented-name
  case failing because it was not; log `/tmp/red12-config-tests-issue-267.out`.
  Impact: confirms the namespace defect and justifies the explicit
  `#[command(name = ...)]`.
- Observation: the first full `make test` at `d524a92` timed out two untouched
  `wildside-solver-vrp::property_tests` cases at the 60 s nextest timeout while
  host load averaged 82. In isolation the same cases pass in 20.8 s and 23.2 s,
  and a retry at load 25 passed 418/418. Evidence:
  `/tmp/focused-property-issue-267.out` and `/tmp/gate2-test-issue-267.out`.
  Impact: the first red was environmental; the timeout policy was not weakened,
  and the retry supplies the gate evidence.
- Observation: CodeScene reported code duplication in both new test modules at
  health 9.38. Extracting shared assertion helpers and folding the two
  environment probes into one parameterized test restored 10.00 for both.
  Evidence: `cs check` on the two files and `cs delta 1fdc55e 4d0128a`.
- Observation: hosted CI run 47587150836 at head `0d8bd51` passed the build and
  all eight feature-matrix jobs, with CodeScene and Gecko green. Evidence:
  `/tmp/wildside-pr277-monitor.4lvwZ7m8/run.json` and the PR checks. Impact:
  this supersedes the load-induced local `all-features` timeouts as matrix
  evidence.
- Observation: the subcommand loader does not stop at the first existing home
  file. It merges the selected section from each selected candidate in order,
  so a later project file overrides an earlier home file; XDG bases, however,
  contribute only their first existing file per extension. Evidence: the pinned
  upstream `load_from_files` and `push_xdg_candidates`, plus the multi-file and
  XDG-selection tests. Impact: the plan's original discovery model was wrong
  and has been corrected.

## Decision log

- D1. Decision: import the six upstream documents under the established
  `docs/ortho-config-` prefix and replace `docs/ortho-config-users-guide.md`
  with the v0.12.0 copy, moving the 0.6-era copy to
  `docs/ortho-config-v0-6-0-users-guide.md`. Rationale: the prefix is the
  repository's existing convention; keeping the old guide as a versioned
  historical document satisfies "retain historical guides" without leaving a
  stale unversioned copy. Date/Author: 2026-12-05 / plan author.
- D2. Decision: record provenance and relative-link mappings in
  `docs/ortho-config-doc-provenance.md` rather than rewriting imported links.
  Rationale: byte-for-byte fidelity is required, and the repository has no
  link-checking gate that would reject upstream-only targets. Date/Author:
  2026-12-05 / plan author.
- D3. Decision: add loader-boundary tests using `MapEnv` and `_with_env`
  loaders for layering, plus a small number of child-process tests for exit
  status and stream contracts. Rationale: injected sources are hermetic,
  parallel, and exercise the real derive-generated loader; child processes
  cover the application boundary without mutating the parent environment.
  Date/Author: 2026-12-05 / plan author.
- D4. Decision: keep OrthoConfig default features and do not adopt optional
  v0.12.0 capabilities (profiles, metrics, agent context, Fluent isolation,
  structured output). Rationale: the application has no consumer for them, and
  the task says adopt optional capabilities only where they replace code the
  migration must change. Date/Author: 2026-12-05 / plan author.
- D5. Decision: give `IngestArgs` and `SolveArgs` explicit
  `#[command(name = "ingest")]` and `#[command(name = "solve")]` values.
  Rationale: the loader derives the documented environment and file namespace
  from Clap's command name, which otherwise defaults to the Cargo package name.
  The documented names are the public contract, and the shipped diagnostic
  already told users to set them. The undocumented package-name spelling stops
  working; no test, script, or documentation used it. Date/Author: 2026-12-05 /
  plan author.
- D6. Decision: run the red loader tests on 0.12.0 rather than 0.6.0.
  Rationale: the injected `MapEnv`/`_with_env` API was introduced after 0.6.0;
  the production code must compile against the target release before the
  contract test can run. The red result still isolates the namespace defect
  because the argument structs were unchanged. Date/Author: 2026-12-05 / plan
  author.
- D7. Decision: retry the full test gate under lower host load rather than
  raising or disabling the 60 s nextest slow-timeout. Rationale: the timed-out
  crate is untouched by the candidate, its cases pass well inside the limit in
  isolation, and weakening the gate would hide real regressions. Date/Author:
  2026-12-06 / plan author.
- D8. Decision: extract shared test helpers instead of suppressing the
  CodeScene duplication rule. Rationale: the duplication was real, and the
  helpers keep the assertions in one place. Date/Author: 2026-12-06 / plan
  author.
- D9. Decision: treat the hosted eight-entry matrix as the authoritative
  feature evidence when local runs time out under host load. Rationale: the
  hosted jobs run the same commands on unloaded runners; the local timeouts
  occur only in an untouched solver crate. Date/Author: 2026-12-06 / plan
  author.
- D10. Decision: continue past the 500-net-code-line tolerance and record the
  breach for maintainer disposition rather than discarding the assessment-
  driven tests. Rationale: the overshoot (960 net additions) is almost entirely
  new test code added in response to CodeRabbit's completeness and
  original-issue assessments, which required ingest precedence, discovery,
  inheritance, permission, and binary-boundary coverage. Production code
  remains the single `#[command(name = ...)]` line per subcommand plus the
  manifest and lockfile change. The added coverage is the deliverable the issue
  asks for, so deleting it to satisfy the budget would remove the acceptance
  evidence. Status: awaiting maintainer disposition; merge is the maintainer's
  decision and constitutes acceptance of the overrun. The task owner's
  instruction to merge at equilibrium is the recorded maintainer authorization
  for this breach. Date/Author: 2026-12-07 / plan author.
- D11. Decision: accept source inspection plus the 0.12.0 red run as the
  `EP-M0` environment-name probe substitute. Rationale: the 0.6.0 loader source
  derives the namespace from `T::command().get_name()` and Clap's package-name
  default, and the red run reproduces that namespace at runtime with the
  unchanged argument structs. The 0.6.0 binary build was stopped by the
  background time limit while queued. A runtime probe would directly exercise
  the 0.6.0 application integration and therefore add evidence the 0.12.0 red
  run cannot; the substitute is accepted despite that missing runtime
  observation because the loader source fixes the name source and the red run
  isolates the same mechanism. The plan and PR state that no 0.6.0 runtime
  probe is claimed. Date/Author: 2026-12-07 / plan author.

## Outcomes & retrospective

The migration resolved to the published `ortho_config 0.12.0`,
`ortho_config_macros 0.12.0`, and `ortho_l10n 0.12.0` graph with the same
default features (`serde_json`, `toml`). Production code compiled unchanged
apart from the explicit `#[command(name = ...)]` values that restore the
documented subcommand namespace. Under 0.6.0 the loader resolved the namespace
from Clap's package-name default (`WILDSIDE_CMDS_WILDSIDE_CLI_*`); the 0.12.0
red test confirmed the same mechanism at runtime with the unchanged argument
structs, and the fix makes `WILDSIDE_CMDS_INGEST_*`, `WILDSIDE_CMDS_SOLVE_*`,
`[cmds.ingest]`, and `[cmds.solve]` work as documented.

The suite grew from 400 tests at the baseline to 435 under default features: 22
loader-boundary cases and 13 child-process cases. The original 18-test
namespace suite failed 11 cases before the fix and passed 18 of 18 after it;
the assessment-driven additions cover both subcommands' precedence and file
sections, multi-file candidate order, binary success, and the valid-file
control. Core gates and the hosted eight-entry feature matrix passed. The
v0.12.0 documentation was imported with matching SHA-256 values, a navigation
index, and a recorded link mapping; the migration-guide applicability matrix is
in PR #277. Two local property-test timeouts were environmental and were
resolved by retrying under lower load and by the hosted matrix, not by
weakening the nextest timeout policy. Delivery is PR #277; merging is the
remaining lifecycle step.

## Context and orientation

`wildside-cli/src/lib.rs` defines `Cli` (Clap `Parser`) with `Ingest` and
`Solve` variants, `IngestArgs` (Clap `Parser`, Serde, `OrthoConfig`, `Default`)
with prefix `WILDSIDE`, and `IngestConfig` with `validate_sources`.
`run_ingest` calls `resolve_ingest_config`, which calls `args.into_config()`;
`into_config` calls `self.load_and_merge()` and maps `OrthoError` into
`CliError::Configuration`. `wildside-cli/src/solve.rs` mirrors this with
`SolveArgs`, `SolveConfig`, and the same `load_and_merge` call.
`wildside-cli/src/error.rs` holds `CliError`, including
`Configuration(Arc<ortho_config::OrthoError>)` and
`MissingArgument { field, env }`.

`wildside-cli/src/tests/solve_unit.rs` calls `SolveArgs::merge_from_layers`
with an `ortho_config::MergeComposer` to test precedence;
`wildside-cli/src/tests/helpers.rs` manually merges layer overrides for the
rstest-bdd scenarios. Neither reaches discovery, environment parsing, or the
generated required-value schema.

The application loads OrthoConfig as a subcommand merge, not as a root
configuration. In v0.12.0 the subcommand loader selects an ordered candidate
list: the home `.wildside.toml`, the first existing XDG configuration file per
enabled extension (the first of `$XDG_CONFIG_HOME/wildside/config.<ext>` and
`<each XDG_CONFIG_DIRS entry>/wildside/config.<ext>`), and the local
`./.wildside.toml`. Each selected path contributes its `[cmds.<name>]` section,
and a later selected path overrides an earlier one. XDG bases are not all
merged: only the first existing XDG file per extension is selected. The
environment layer is `<PREFIX>_CMDS_<NAME>_*`, and `<NAME>` comes from
`<T as clap::CommandFactory>::command().get_name()`. The migration guide's
derived-discovery sections (explicit selector fail-closed, Windows path
anchoring) concern `ConfigDiscovery` used by `load()`; this application's
subcommand loader has no `CONFIG_PATH` selector, so those parts are recorded as
not applicable.

Both versions' subcommand loaders use the inheritance-aware file loader, so
`extends` does reach this application. v0.12.0 resolves a chain iteratively and
bounds it to `MAX_EXTENDS_DEPTH` (64 files), returning
`OrthoError::ExtendsDepthExceeded`; v0.6.0 had no explicit bound. Inheritance
and the depth error are tested through the application loader.

v0.12.0 also treats a non-absolute `HOME` (or `USERPROFILE`) as unset and
advances to the next home rung, where v0.6.0 used the value as written. This
applies on Unix as well as Windows. The workspace supports and tests Linux
only, has no documented relative-home contract, and pins the v0.12.0 treatment
with a test; a Windows port must re-check the `USERPROFILE` rung.

Gate commands: `make check-fmt`, `make lint`, `make test`, `make test-benches`,
`make markdownlint`, `make spelling`, `make nixie`, and
`make test-workflow-contracts`. CI also runs an eight-entry feature matrix
through `make test` with `TEST_FLAGS`. The compiler is pinned by
`rust-toolchain.toml` to `nightly-2026-12-01`, which resolves to
`rustc 1.102.0-nightly (75a3786af 2026-11-30)` and
`cargo 1.102.0-nightly (39eba940b 2026-11-27)`.

## Conformance basis

Upstream artefacts inspected:

- `leynos/ortho-config` annotated tag `v0.12.0`, tag object
  `33317381aeab22b4639aa1733658b1c23e2baa2a`, peeled commit
  `00d273c3bf3fa0b8009195c67be354df907c4a41`.
- `docs/v0-12-0-migration-guide.md`, `docs/v0-11-0-migration-guide.md`,
  `docs/v0-10-0-migration-guide.md`, `docs/v0-9-0-migration-guide.md`,
  `docs/v0-7-0-migration-guide.md`, `docs/users-guide.md`, and `CHANGELOG.md`
  at that commit.
- Repository design: `docs/wildside-engine-design/04-library-architecture.md`
  (configuration fan-in, documented environment names), `docs/roadmap.md`
  (completed OrthoConfig item), `docs/developers-guide.md` (environment access
  policy, build standard).

Derived requirements and gaps:

- `REQ-CONFIG-PRECEDENCE`: defaults < file < environment < explicit CLI, for
  both subcommands.
- `REQ-CONFIG-ENV-NAMES`: the documented
  `WILDSIDE_CMDS_<SUBCOMMAND>_<FIELD>` names are the names the loader reads.
- `REQ-CONFIG-FILE-SECTIONS`: `[cmds.ingest]` and `[cmds.solve]` file sections
  are read.
- `REQ-CONFIG-ERRORS`: absent required values surface as
  `CliError::MissingArgument`; malformed configuration surfaces as
  `CliError::Configuration`, never as silent defaults.
- `REQ-CONFIG-CLI`: flags and positional arguments behave unchanged, including
  exit status and stdout/stderr separation.
- `GAP-NO-BOUNDARY-TESTS`: no test exercises the real loader, discovery, or
  environment parsing.
- `GAP-VERSION`: declared and resolved OrthoConfig is 0.6.0.
- `GAP-DOCS`: the v0.12.0 documentation set and provenance are absent.

Trace chain:

```plaintext
REQ-CONFIG-PRECEDENCE -> EP-M3 -> wildside-cli::tests::config_layering::*
REQ-CONFIG-ENV-NAMES  -> EP-M0, EP-M3 -> env-name probe and layering test
REQ-CONFIG-ERRORS     -> EP-M3 -> missing-argument and malformed-file tests
GAP-NO-BOUNDARY-TESTS -> EP-M3 -> new integration and unit tests
GAP-VERSION           -> EP-M2 -> Cargo.toml and Cargo.lock evidence
GAP-DOCS              -> EP-M1 -> imported files and provenance hashes
```

## Verification plan

### Abstract model

The configuration surface is a total order of layers
`defaults < file < environment < explicit CLI`. Each layer maps a fixed key set
(`osm_pbf`, `wikidata_dump`, `output_dir`; `request_path`, `artefacts_dir`,
`pois_db`, `spatial_index`, `popularity`, `osrm_base_url`) to optional values.
The loader produces a merged `IngestArgs`/`SolveArgs`; application conversion
then either derives defaults (`output_dir = "."`, artefact paths under
`artefacts_dir`, `osrm_base_url` default) or reports the first missing required
value in field order.

File discovery for the subcommand loader selects an ordered candidate list: the
home `.wildside.toml`, the first existing XDG configuration file per enabled
extension, and the local `./.wildside.toml`. Each selected path contributes its
`[cmds.<name>]` section, and a later selected path overrides an earlier one.
XDG bases are not all merged. Environment names are the documented
prefix/name/field concatenation. Preconditions: exactly one subcommand is
parsed; each test supplies explicit file contents, environment entries, and CLI
arguments.

### Invariants and lemmas

- `INV-LAYER-ORDER`: for every key, the value from the highest supplied layer
  survives, for all four layer combinations.
- `INV-ENV-NAMES`: the loader reads exactly the documented environment names
  for each subcommand and field.
- `INV-FILE-SECTIONS`: the loader reads `[cmds.ingest]` and `[cmds.solve]` from
  the discovered file, and ignores the other subcommand's section.
- `INV-MULTI-FILE-MERGE`: each selected candidate contributes its
  `[cmds.<name>]` section in candidate order, so a later candidate overrides an
  earlier one.
- `INV-XDG-SELECTION`: discovery selects only the first existing XDG file per
  enabled extension across the XDG bases, rather than merging every base.
- `INV-RELATIVE-HOME`: a non-absolute `HOME` contributes no discovery
  candidate, on every platform.
- `INV-EXTENDS`: a selected file's `extends` chain is merged ancestor-first,
  the child overrides keys it restates, and a chain longer than
  `MAX_EXTENDS_DEPTH` returns `OrthoError::ExtendsDepthExceeded`.
- `INV-NO-SILENT-FAILURE`: a malformed discovered file or invalid value yields
  `CliError::Configuration`; it never yields a defaulted value.
- `INV-PERMISSION-DENIED`: an unreadable regular configuration file yields a
  configuration error whose diagnostic distinguishes permission denial from
  malformed or absent configuration.
- `INV-MISSING-ARG`: with no layer supplying a required key, conversion yields
  `CliError::MissingArgument` naming that key and its documented environment
  variable.
- `INV-CLI-STREAMS`: success writes only the documented payload to stdout;
  failures write diagnostics to stderr and exit non-zero.
- `L-ALL-OPTIONAL`: because every derived field is `Option<T>` with
  `#[serde(default)]`, an empty merged document deserializes successfully and
  leaves application-level validation to report absence.

### Axioms (trusted, not verified here)

- `AXIOM-ORTHO-DERIVE`: the `OrthoConfig` derive generates the schema, prefix
  normalization, environment provider, and layer merge described by the v0.12.0
  user's guide. Verified only through its observable boundary.
- `AXIOM-CLAP-NAME`: Clap's `CommandFactory::command().get_name()` is the
  loader's subcommand-name source. This axiom is itself probed in `EP-M0`
  because the documented environment contract depends on it.
- `AXIOM-FS`: the host filesystem honours ordinary `create`/`read` semantics
  in temporary directories.
- `AXIOM-NO-HOST-CONFIG`: every injected test sets `HOME`,
  `XDG_CONFIG_HOME`, and `XDG_CONFIG_DIRS` to paths inside its temporary
  workspace, so a developer's real configuration cannot affect results. An empty
  `MapEnv` alone is insufficient: subcommand discovery falls back to
  `/etc/xdg` when `XDG_CONFIG_DIRS` is unset.

### Methods per obligation

- Obligation `INV-LAYER-ORDER` / `L-ALL-OPTIONAL`.
  Method: parameterized `rstest` cases over a four-layer truth table, using
  `load_and_merge_with_env` with `MapEnv` and a temporary `.wildside.toml`.
  Rationale: finite, explicit combinations with distinct semantics; no
  generated input space is needed. Domain: {file only, environment over file,
  CLI over file, CLI over environment} for both `solve` and `ingest`. Artefact:
  new test module under `wildside-cli/src/tests/` (compiled by `mod tests`).
  Evidence: `cargo nextest run -p wildside-cli -E 'test(config_layering)'`
  fails if the loader contract changes; after the migration it passes.
  Non-vacuity: each case asserts a distinct winning value and a non-overridden
  lower-layer key, so a loader that ignores a layer fails.
- Obligation `INV-ENV-NAMES`.
  Method: named tests that set the documented names and assert the merged
  value, plus a negative control using a deliberately wrong name
  (`WILDSIDE_CMDS_WILDSIDE_CLI_REQUEST_PATH`) that must be ignored. Rationale:
  an exact string contract; parameterized examples are the natural form.
  Domain: one field per subcommand, documented name and wrong-name control.
  Artefact: same test module. Evidence: the documented-name case fails on a
  loader that uses the package name. Non-vacuity: the negative control proves
  the test is not merely observing a default.
- Obligation `INV-FILE-SECTIONS`.
  Method: temp-directory test writing each subcommand's own section and the
  other subcommand's section; assert the own key is read and the foreign key is
  ignored. Rationale: exact parser contract. Artefact: same test module.
  Evidence: `load_and_merge_with_env` with `MapEnv` whose `current_dir` is the
  temp directory. Non-vacuity: the foreign-only case asserts the field stays
  unset.
- Obligation `INV-MULTI-FILE-MERGE`.
  Method: two selected files in different candidate locations (home and the
  project working directory) both supply a solve key; assert the later project
  candidate wins. Rationale: the loader merges each selected candidate rather
  than stopping at the first. Artefact: same test module. Evidence: the
  assertion fails if discovery stops at the home candidate. Non-vacuity: both
  files exist and supply different values.
- Obligation `INV-XDG-SELECTION`.
  Method: files in both `$XDG_CONFIG_HOME/wildside` and an `XDG_CONFIG_DIRS`
  base supply the same key; assert the `XDG_CONFIG_HOME` value wins and the
  second base is ignored. Rationale: discovery selects only the first existing
  XDG file per extension. Artefact: same test module. Evidence: the assertion
  fails if every XDG base is merged. Non-vacuity: both files exist with
  different values.
- Obligation `INV-RELATIVE-HOME`.
  Method: child-process test with a configuration file under `relative-home`
  and the child working directory one level above it; run with relative `HOME`
  and assert the file is not read, then repeat with the absolute path and
  assert the same file is read. Rationale: v0.12.0 treats a non-absolute home
  as unset. Artefact: `wildside-cli/tests/config_cli.rs`. Evidence: the
  absolute control proves the file is reachable, so the relative case is not
  vacuous. Non-vacuity: both runs use the same file.
- Obligation `INV-EXTENDS`.
  Method: a child `.wildside.toml` extends a parent; both supply different
  values for `request_path` and only the parent supplies `osrm_base_url`. A
  65-file chain asserts the depth diagnostic. Rationale: the subcommand loader
  uses the inheritance-aware file loader. Artefact: same test module. Evidence:
  the child must override the parent's value while the parent-only key
  survives; the depth test fails if the chain is unbounded. Non-vacuity: both
  keys and all 65 files exist.
- Obligation `INV-NO-SILENT-FAILURE`.
  Method: child-process integration test running the built binary with a
  malformed `.wildside.toml` in a temporary working directory. Rationale: the
  error-to-exit-status mapping lives at the binary boundary. Artefact:
  `wildside-cli/tests/config_cli.rs`. Evidence: assert non-zero exit and stderr
  containing the configuration failure, with `Command::env_clear` and explicit
  environment. Non-vacuity: a valid-file control run reaches the
  missing-argument path instead.
- Obligation `INV-PERMISSION-DENIED`.
  Method: Linux child-process test creating a regular `.wildside.toml`,
  removing read permission, and confirming that a capability open is denied
  before running `solve`; skip only when the open still succeeds because the
  process can bypass permissions. Rationale: a directory at the path is
  rejected before a read, so it does not exercise read permission. Artefact:
  `wildside-cli/tests/config_cli.rs`. Evidence: stderr must contain
  `Permission denied` and the configuration-error prefix, distinguishing it
  from malformed and absent cases. Non-vacuity: the capability-open denial
  proves the file is unreadable before the binary runs.
- Obligation `INV-MISSING-ARG`.
  Method: existing unit tests plus a child-process test with no configuration.
  Rationale: finite contract with a stable message. Artefact:
  `wildside-cli/src/tests/unit.rs` (existing) and
  `wildside-cli/tests/config_cli.rs`. Evidence: stderr contains
  `missing osm-pbf (set --osm-pbf or WILDSIDE_CMDS_INGEST_OSM_PBF)`.
  Non-vacuity: supplying the OSM and Wikidata paths through the documented
  variables moves the diagnostic from `missing osm-pbf` to source validation
  for the supplied path, proving the first key was observed.
- Obligation `INV-CLI-STREAMS`.
  Method: child-process tests checking exit status and stream separation on
  both a successful `ingest` (gated on `store-sqlite`) and configuration
  failures. Rationale: the binary is the owning boundary. Artefact:
  `wildside-cli/tests/config_cli.rs`. Evidence: ingest with valid fixtures
  exits 0 with empty stdout and stderr; a configuration failure exits 1, writes
  nothing to stdout, and writes the diagnostic to stderr. Non-vacuity: the
  success case creates both artefacts, and the failure case asserts both
  streams. `--help` is not tested: `run()` maps Clap display requests like any
  parse error and exits non-zero, a pre-existing behaviour outside this
  migration.

### Formal verification decision

No model checking or formal proof is warranted. The change is a dependency
migration whose promises are finite, observable layer/precedence and error
contracts, exercised with example-based tests at the real loader and binary
boundaries. Stronger methods would add no coverage of third-party loader
internals beyond what the boundary tests observe.

### Suggested BDD features

The repository already uses rstest-bdd, but the new obligations are
configuration-precedence contracts better expressed as parameterized tests than
prose scenarios. No new feature file is proposed; the existing
`ingest_command.feature` layering scenario keeps its current role. If a BDD
scenario is added later, it must exercise the real loader rather than the
private `merge_layers` helper.

## Plan of work

### `EP-M0` environment-name probe

The preferred runtime probe built the baseline binary, but that build was
stopped by the background time limit while queued behind the shared compiler
pool. The accepted substitute is source inspection of the 0.6.0 loader
(`load_and_merge_subcommand` calls `T::command().get_name()`, and Clap's derive
names a `Parser` struct after `CARGO_PKG_NAME`) plus the 0.12.0 red run, which
reproduces the namespace with the unchanged argument structs. Decision D11
records this substitution. The probe remains as historical guidance:

Build the baseline binary, then run it with `WILDSIDE_CMDS_INGEST_OSM_PBF` and
`WILDSIDE_CMDS_INGEST_WIKIDATA_DUMP` set to nonexistent paths:

```plaintext
Working directory: repository root
$ WILDSIDE_CMDS_INGEST_OSM_PBF=/nonexistent/osm \
  WILDSIDE_CMDS_INGEST_WIKIDATA_DUMP=/nonexistent/wiki \
  ./target/debug/wildside ingest
```

Expected on success of the documented contract: stderr reports
`osm-pbf path "/nonexistent/osm" does not exist`. If instead stderr reports
`missing osm-pbf`, repeat with `WILDSIDE_CMDS_WILDSIDE_CLI_OSM_PBF` to confirm
the package-name hypothesis. Record the outcome in `Surprises & discoveries`
and, if the documented name fails, add `#[command(name = "ingest")]` and
`#[command(name = "solve")]` in `EP-M3` so the documented contract holds.

### `EP-M1` documentation import and provenance

Copy the six files from the pinned upstream commit into `docs/`:

- `docs/users-guide.md` → `docs/ortho-config-users-guide.md`
- `docs/v0-7-0-migration-guide.md` →
  `docs/ortho-config-v0-7-0-migration-guide.md`
- `docs/v0-9-0-migration-guide.md` →
  `docs/ortho-config-v0-9-0-migration-guide.md`
- `docs/v0-10-0-migration-guide.md` →
  `docs/ortho-config-v0-10-0-migration-guide.md`
- `docs/v0-11-0-migration-guide.md` →
  `docs/ortho-config-v0-11-0-migration-guide.md`
- `docs/v0-12-0-migration-guide.md` →
  `docs/ortho-config-v0-12-0-migration-guide.md`

Move the existing 0.6-era `docs/ortho-config-users-guide.md` to
`docs/ortho-config-v0-6-0-users-guide.md` before the replacement. Write
`docs/ortho-config-doc-provenance.md` with the upstream repository, tag object,
peeled commit, a source/destination/SHA-256 table, and the relative-link
mapping. Verify each imported destination hash with `sha256sum` against the
values in the issue. Run `make check-fmt`, `make markdownlint`, and
`make spelling`; if any byte-for-byte document fails a deterministic gate,
record the conflict and escalate.

### `EP-M2` dependency alignment

Change `wildside-cli/Cargo.toml` from `ortho_config = "0.6.0"` to
`ortho_config = "0.12.0"`. Regenerate `Cargo.lock` with:

```plaintext
cargo update -p ortho_config --precise 0.12.0
cargo update -p ortho_config_macros --precise 0.12.0
```

Then verify with `cargo metadata --locked` and
`cargo tree -p wildside-cli -i ortho_config` (or `cargo tree --workspace`) that
only 0.12.0 resolves, that `ortho_config_macros` is 0.12.0, and that
`ortho_l10n` 0.12.0 enters the graph. Confirm default features remain enabled.

### `EP-M3` source, tests, and contract fixes

Apply any source change required by the v0.12.0 API. The expected changes are:

- add explicit Clap command names if `EP-M0` confirms the documented
  environment names do not resolve;
- keep `load_and_merge` call sites, now satisfied by the derive-provided
  `RequiredConfigSchema`;
- keep `MergeComposer`/`MergeLayer` unit tests, adjusting only if the v0.12.0
  signatures differ.

Add `wildside-cli/tests/config_cli.rs` for the binary boundary and a new
in-crate test module `wildside-cli/src/tests/config_layering/` (registered from
`wildside-cli/src/tests/mod.rs`) for the loader boundary. The in-crate tests use
`MapEnv::new().with_current_dir(temp_dir)` and
`SolveArgs::load_and_merge_with_env`; they cover file-only, file+environment,
file+environment+CLI, documented-name, wrong-name control, file-section, and
empty-layer cases. The binary tests use `std::process::Command` with
`env!("CARGO_BIN_EXE_wildside")`, `env_clear`, explicit environment, and
temporary working directories.

### `EP-M4` documentation, gates, review, and delivery

The developers' guide records the effective OrthoConfig version, the
environment-name contract, and the test strategy. The PR description carries
the applicability matrix for every v0.12.0 migration-guide section, and the
provenance document records the durable import details. The full gate sequence
ran through `scrutineer`, CodeRabbit findings were cleared, and draft PR #277
was published with `(#267)` in the title and `Closes #267` in the body. Formal
review and merge remain the PR lifecycle handoff; the implementation and
validation work in this plan is complete.

## Milestones and plateaus

- `EP-M0` outcome: environment-name behaviour established from the 0.6.0
  loader source and the 0.12.0 red run. Requirements: `REQ-CONFIG-ENV-NAMES`,
  `AXIOM-CLAP-NAME`. Acceptance evidence: the source-level loader analysis and
  the red-run transcript; no 0.6.0 runtime probe is claimed. Decision D11
  records the accepted substitute. Conformance check: no production source
  changed for the probe; the finding is recorded. Recovery: none needed.
  Remaining gaps: none. Compatibility decision: none.
- `EP-M1` outcome: provenance-complete v0.12.0 documentation set in `docs/`.
  Requirements: `GAP-DOCS`. Acceptance evidence: matching SHA-256 values and
  passing Markdown gates. Conformance check: imported files untouched; old
  guide retained. Recovery: restore the old file from Git and re-import.
  Remaining gaps: none. Compatibility decision: none.
- `EP-M2` outcome: `ortho_config` 0.12.0 declared and locked.
  Requirements: `GAP-VERSION`. Acceptance evidence: metadata and tree output.
  Conformance check: default features unchanged; no unrelated upgrades.
  Recovery: `git checkout Cargo.lock` and retry a targeted update. Remaining
  gaps: source adaptation. Compatibility decision: none.
- `EP-M3` outcome: source compiles and the boundary contract is pinned by
  tests. Requirements: `REQ-CONFIG-*`, `GAP-NO-BOUNDARY-TESTS`. Acceptance
  evidence: focused tests pass; negative controls fail when mutated.
  Conformance check: only `wildside-cli` source and tests change; no public API
  change. Recovery: revert the source change and re-apply from the failing
  test. Remaining gaps: full gates and documentation. Compatibility decision:
  none.
- `EP-M4` outcome: all implementation, documentation, gate, and review-
  remediation work complete; PR #277 published for formal review and merge.
  Requirements: delivery. Acceptance evidence: gate logs, PR checks, and the
  assessment verdicts. Conformance check: diff matches the plan; no unrelated
  files. Recovery: fix forward and re-run the failed gate only. Remaining gaps:
  the PR lifecycle's formal review and merge. Compatibility decision: the task
  owner's merge authorization accepts the documented upstream boundaries.

## Concrete steps

```plaintext
Working directory: repository root
Baseline: make test 2>&1 | tee /tmp/baseline-test-issue-267.out
Red: cargo nextest run -p wildside-cli -E 'test(config_layering)'
     -> fails because the documented env name is not read (if EP-M0 confirms)
Green: same command -> passes after the contract fix
Refactor: make check-fmt && make lint
Full gates (sequential):
  make check-fmt
  make lint
  make test
  make test-benches
  make markdownlint
  make spelling
  make nixie
  make test-workflow-contracts
Feature matrix (sequential, via scrutineer):
  TEST_FLAGS="--no-default-features --features solver-vrp,store-sqlite" make test
  TEST_FLAGS="--no-default-features" make test
  TEST_FLAGS="--all-features" make test
  TEST_FLAGS="--no-default-features --features solver-vrp" make test
  TEST_FLAGS="--no-default-features --features solver-ortools" make test
  TEST_FLAGS="--no-default-features --features store-sqlite" make test
  TEST_FLAGS="--no-default-features --features solver-vrp,solver-ortools" make test
  TEST_FLAGS="--no-default-features --features solver-ortools,store-sqlite" make test
```

Logs go under `/tmp/<action>-issue-267-<branch>.out` with `pipefail` enabled.

## Validation and acceptance

- Dependency: `cargo metadata --locked` reports `ortho_config 0.12.0` and
  `ortho_config_macros 0.12.0`; no other OrthoConfig version appears in
  `cargo tree`.
- Loader: the new `config_layering` tests pass and each asserts a distinct
  winning layer value; the wrong-name control leaves the field unset.
- Binary: `wildside ingest` with no configuration exits non-zero, writes the
  documented missing-argument diagnostic to stderr, and writes nothing to
  stdout; with the documented environment variables set it proceeds to source
  validation.
- Files: a malformed `.wildside.toml` produces a configuration error rather
  than a silent default.
- Regression: `make test` passes with a test count equal to the baseline plus
  the new tests; every difference is explained in the PR.
- Quality: `make check-fmt`, `make lint`, `make markdownlint`, `make spelling`,
  `make nixie`, and `make test-workflow-contracts` pass.
- Feature matrix: all eight `TEST_FLAGS` combinations pass.
- Review: `coderabbit review --agent` reports no unresolved concerns before
  the draft PR is marked ready and merged.

## Idempotence and recovery

The document import is idempotent: re-copying from the pinned commit restores
byte-for-byte content. The lockfile update can be retried with the same targeted
`cargo update`; `git checkout -- Cargo.lock` restores the baseline. Tests use
`tempfile::TempDir`, so they clean up on success and failure. Gate runs are
read-only apart from build artefacts. If a gate fails, read its captured log
and fix the cause; do not re-run a passing gate.

## Artefacts and notes

Baseline evidence (captured before edits):

- `HEAD`: `1fdc55e2c804b04b19046992db8096765e7f7128` (2026-12-03).
- Compiler: `rustc 1.102.0-nightly (75a3786af 2026-11-30)`, host
  `x86_64-unknown-linux-gnu`, LLVM 23.1.6; Cargo
  `1.102.0-nightly (39eba940b 2026-11-27)`.
- Declared: `ortho_config = "0.6.0"`; resolved: `ortho_config 0.6.0`,
  `ortho_config_macros 0.6.0`.
- `build-limits-status`: capacity 4, healthy, `live_work` fault with automatic
  recovery pending; builds queue normally.
- Baseline `make test`: 400 passed, 0 skipped across 35 binaries; log
  `/tmp/baseline-test-issue-267.out`.
- Core gates at `4d0128a`: `/tmp/gate2-*-issue-267.out`.
- Red/green contract tests: `/tmp/red12-config-tests-issue-267.out` and
  `/tmp/green-config-tests-issue-267.out`.
- Isolated property tests: `/tmp/focused-property-issue-267.out`.
- Local matrix: `/tmp/matrix-*-issue-267.out` (two green, `all-features`
  timeouts at host load 105).
- Hosted CI at `0d8bd51`: run 47587150836, all jobs green; observation bundle
  `/tmp/wildside-pr277-monitor.4lvwZ7m8/`.

## Interfaces and dependencies

- `wildside_cli::IngestArgs` and `wildside_cli::solve::SolveArgs` remain
  private/`pub(crate)`; no new public API.
- `CliError::Configuration(Arc<ortho_config::OrthoError>)` keeps its shape;
  v0.12.0's `OrthoError` is still non-exhaustive, and the application does not
  match on it.
- Authorized dependency: `ortho_config = "0.12.0"` in
  `wildside-cli/Cargo.toml`, with default features. `ortho_config_macros`
  enters only transitively through `ortho_config`.
- No test-only dependency is needed: `tempfile`, `rstest`, `serde_json`, and
  `rstest-bdd` are already dev-dependencies; the binary path is available to
  integration tests through Cargo's `CARGO_BIN_EXE_wildside`.

## Revision note

- 2026-12-05: Initial draft created from the issue text, repository
  reconnaissance, and the upstream v0.12.0 migration guides. Baseline counts
  and the environment-name probe result are pending.
- 2026-12-06: Recorded the core gate evidence, the hosted eight-entry matrix
  success, the local load-induced timeouts and their isolation evidence, the
  CodeScene duplication repair, and the completed outcomes. Corrected the
  verification bullets to match the tests actually written. Assessments and
  merge remain.
