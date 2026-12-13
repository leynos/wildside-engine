# Developers guide

This guide records the local tooling expected by the Continuous Integration
(CI) workflow.

> **Imported OrthoConfig references.** The imported OrthoConfig guides keep
> their upstream-relative links. If a link lands here rather than on the
> upstream development guide, use the
> [OrthoConfig documentation index](ortho-config-documentation.md) to reach the
> pinned upstream targets.

## Rust toolchain

The repository pins Rust in [`rust-toolchain.toml`](../rust-toolchain.toml).
Developers should let `rustup` install that toolchain automatically when
entering the workspace or running Cargo commands.

The required components are:

- `rustfmt`, for formatting checks.
- `clippy`, for lint checks with warnings denied.
- `llvm-tools-preview`, for tools that need LLVM coverage support.
- `rust-analyzer`, for language-server support in editors and agent tooling.

The CI workflow uses the shared `setup-rust` action[^1] without an explicit
`toolchain` input. The action reads `rust-toolchain.toml`, so local and CI
builds use the same nightly and component list.

## Development build footprint

The Concordat `rust-dev-build-footprint` rule keeps default development builds
small. The workspace `Cargo.toml` sets `incremental = false` and `debug = 0` in
`[profile.dev]`, and the test profile inherits both, so builds keep no
incremental compilation state and no debug information. The trade-off is that a
debugger sees no source-level debug information or line tables in a default
development build and every rebuild recompiles whole crates. To debug, run with
`CARGO_PROFILE_DEV_DEBUG=true`; to rebuild incrementally, set
`CARGO_INCREMENTAL=1`. `.cargo/config.toml` also sets
`[unstable] embed-metadata = false`, the native Cargo key for dated nightlies
from 2026-07-31, so Cargo coordinates metadata output itself. No raw rustc
metadata flags are used. `tests/workflow_contracts/build_footprint_test.py`
holds all three settings.

## Rust build standard

The Concordat `rust-build-defaults` rule sets the estate's build defaults, and
`.cargo/config.toml` carries them, so a bare `cargo build` gets them:

- Every `rustflags` source enables the parallel `rustc` frontend with
  `-Zthreads=8`.
- The `cfg(target_os = "linux")` source also links with `mold`. macOS and
  Windows keep their platform linker. CI installs `mold` through `setup-rust`'s
  `install-mold` input, and through the mutation workflow's input of the same
  name.

Cargo applies a single `rustflags` source rather than merging them, and an
assigned `RUSTFLAGS` replaces every source. So each source repeats the frontend
flag, and the Makefile's gate recipes (`test`, `test-benches` and `typecheck`)
compose both flags onto `-D warnings` and any inherited `RUSTFLAGS` through
`GATE_RUSTFLAGS`; `make build` does the same for a debug binary, while
`make release` adds neither flag. The Whitaker line in `lint` keeps its own
`RUSTFLAGS`, because Whitaker builds its lint driver on a different toolchain
that must not inherit these flags.

The Makefile chooses the linker flag from the host, so a gate or debug build
that sets `CARGO_BUILD_TARGET` or passes `--target` is refused with an error;
run `cargo` directly to cross-compile. Coverage assigns `-D warnings` alone
through `setup-rust`, so a measurement stays on the platform linker. The
mutation workflow's `setup-commands` writes the complete value to `GITHUB_ENV`,
because `setup-rust` exports `-D warnings` alone and that would otherwise
displace the configuration under `cargo-mutants`.
`tests/workflow_contracts/build_standard_test.py` holds the configuration, the
Makefile composition, the target refusal and the CI provisioning.

### Cognitive complexity gate

Whitaker's experimental `macro_aware_cognitive_complexity` gates cognitive
complexity at 9, CodeScene's ceiling, because it skips branching a macro
generated; `dylint.toml` opts in through the `experimental` key in its
`[whitaker]` table. `make lint` runs Whitaker on the whole workspace
(DF12-120), so Clippy's `cognitive_complexity` gate is gone. An older local
`whitaker_suite` may not include the Whitaker lint, in which case `make lint`
passes without that check: rerun `whitaker-installer` when upgrading from an
older suite. Fix a finding by extracting named helpers, never by raising the
threshold.

### Cranelift is not the development backend

The Cranelift codegen backend is not part of this repository's standard,
because the repository's own suite does not pass under it. Measured on
2026-10-31 on the pinned `nightly-2026-10-30`, running `make test` with
`TEST_FLAGS=--no-fail-fast`, `CARGO_UNSTABLE_CODEGEN_BACKEND=true`,
`CARGO_PROFILE_DEV_CODEGEN_BACKEND=cranelift` and
`CARGO_PROFILE_TEST_CODEGEN_BACKEND=cranelift` and nothing else changed, 389 of
392 tests pass and three `wildside-cli` tests abort with `SIGABRT` (a
Cranelift-compiled panic does not find its unwind handler):

- `wildside-cli tests::solve_steps::solve_happy_path`
- `wildside-cli tests::solve_steps::solve_invalid_request`
- `wildside-cli tests::solve_unit::load_solve_request_decodes_json`

The same suite on the LLVM backend passes. Re-run this measurement on the next
toolchain bump, and adopt the backend, through `[unstable] codegen-backend` and
`[profile.dev] codegen-backend = "cranelift"`, when the suite passes under it.

## Fetching dependencies before tests

The environment-policy configuration test starts its own offline
`cargo metadata --no-deps` on the workspace. Cargo resolves dependencies while
it holds the package-cache lock in `$CARGO_HOME`, so a nested `cargo` that
resolves cold can wait on another repository's build for many minutes.

`make test` runs `cargo fetch --locked` first. `ci.yml` and `coverage-main.yml`
run the same command as an unconditional step before their test, bench and
coverage steps, with no `|| true`. A failed fetch stops the run. Prepare a
direct or offline run with `cargo fetch --locked` first.

The estate lint rule `nested-cargo-offline-tests` reads the workflow steps and
the spawns. It cannot read this Makefile's `test` recipe, because the build
standard's target guard is a `$(error ...)` text that its shell reader rejects,
so it reports that one finding as indeterminate.

## Diagram tooling

Markdown diagram validation uses Mermaid CLI, `nixie-cli`, and `merman-cli`.
The CI workflow installs them before running `make nixie`:

- Mermaid CLI is installed with Bun and verified with `mmdc --version`.
- `nixie-cli` 1.1.0 and `merman-cli` 0.7.0 are installed by the shared
  `install-nixie` action, which downloads prebuilt, verified Merman release
  assets instead of compiling them.

Local validation can use the same Make target:

```sh
make nixie
```

## Spelling policy

Run the spelling gate with:

```sh
make spelling
```

`TYPOS_CONFIG_BUILDER_VERSION` in the `Makefile` pins the
`typos-config-builder` release the gate runs (currently `v0.1.3`). Raise it
together with the regenerated `typos.toml`, never on its own.

The gate enforces en-GB-oxendict spelling across tracked text, including hidden
files, and also enforces the shared phrase corrections Typos cannot express.
`make markdownlint` depends on the same gate.

The tracked `typos.toml` is regenerated on every run from the live shared
dictionary and the repository-specific `typos.local.toml` overlay. Never edit
generated entries by hand; add only narrow repository terminology to the
overlay. Because the dictionary is live, `typos.toml` must never be drift
checked in continuous integration.

The shared `typos-config-builder` CLI refreshes the estate dictionary into the
untracked `.typos-oxendict-base.toml` cache only when the authoritative copy is
newer; `.typos-oxendict-base.json` records refresh metadata. A valid cache
remains usable when the network is unavailable. Keep repository exceptions
narrow: preserve external APIs, formal names, wire values and immutable
fixtures without adding ordinary bare-word exceptions.

Continuous integration installs Nixie 1.1.0 and Merman CLI 0.7.0 before
validating the repository's Mermaid diagrams with `make nixie`.

## Environment access policy

No code in this workspace reads or mutates the process environment ambiently.
`std::env::var`, `var_os`, `vars`, `vars_os`, `set_var` and `remove_var` are
listed under `disallowed-methods` in [`clippy.toml`](../clippy.toml), and
`clippy::disallowed_methods` is denied, so `make lint` rejects a direct call in
any package, target or feature. `std::env::set_current_dir` is listed too: pass
a directory in (or use `Command::current_dir` for a child process) instead of
changing the working directory of the whole process.

The rule exists for test throughput as much as for design. A test that mutates
the parent process environment forces the whole suite that touches that
variable to run serially, which wastes cores in CI and hides ordering bugs.
Injected seams keep tests hermetic and parallel.

### Choosing a seam

Pick the lightest shape that fits the boundary, judged by how many call sites
it has and whether it is expected to grow.

- **Explicit value.** One variable read by one caller: pass the resolved value
  as an argument. Nothing else is warranted.
- **Narrow reader closure.** A small reusable boundary: the module owns a
  private function taking an `FnOnce(&str) -> Result<String, VarError>` (or the
  `OsString`-typed equivalent) instead of reading the process itself.
- **Shared environment trait.** Only when several variables feed one boundary,
  or many tests must mock it. Production supplies the real reader and tests
  supply a stub. A trait for a single-variable, single-caller site recreates
  the ambient coupling one layer down, so reviewers should reject it.

### Composition roots

A genuine executable composition root, such as a binary's `main`, may read the
environment directly. It carries an item-scoped attribute naming the reason:

```rust
#[expect(clippy::disallowed_methods, reason = "composition root for WILDSIDE_DB")]
fn database_url() -> Option<String> {
    std::env::var("WILDSIDE_DB").ok()
}
```

Use `expect` rather than `allow`. When the site later gains a seam, the
expectation goes unfulfilled and warns, so the exception removes itself instead
of rotting.

### Tests and child processes

Tests never mutate the parent process environment. A test that needs a
controlled environment for a spawned binary builds the child's environment
explicitly with `Command::env_clear`, `Command::env` and `Command::env_remove`,
forwarding only what the scenario needs. An in-process test supplies a stub
through the seam instead. Because nothing mutates shared process state, no test
needs a serialization group for environment reasons; a nextest group is
justified only by a documented structural constraint such as a fixed port or a
shared on-disk fixture.

No test in this repository starts a nested `cargo` compile, so no nextest group
is configured for one.

### Contract

Two test files hold the policy in place. Neither compiles anything: a test that
ran Clippy over a fixture crate to prove the lint fires was deleted under the
user's ruling of 28 November 2026 (no compile time spent testing test
infrastructure).

[`tests/clippy_env_policy_tests.rs`](../tests/clippy_env_policy_tests.rs)
guards the configuration that makes the lint fire. It fails if any of the seven
entries leaves `clippy.toml`, if the deny is downgraded, if a package joins or
leaves the workspace, if a package stops enforcing the rule, if the Make lint
target stops covering every target and feature, or if the CI lint step
overrides the Clippy flags. It embeds each file with `include_str!`, so moving
or deleting one is a compile failure rather than a runtime error. The package
list comes from `cargo metadata` rather than `[workspace].members`, because
Cargo also promotes an in-tree path dependency to a member without an entry in
that array, and is then compared with the eight names it expects.

A further file, [`clippy_env_policy_source_tests.rs`][source-scan], parses the
sources themselves and rejects any `allow` of `clippy::disallowed_methods`, of
its group `clippy::style`, or of `clippy::all` or `warnings`.
`clippy::allow_attributes` does not fire on inner attributes, so a crate-level
`#![allow(clippy::disallowed_methods)]` would otherwise switch the policy off
for a whole crate with every other contract and the lint gate green. Naming a
group is enough to do the same, because Clippy places `disallowed_methods` in
`style`.

[source-scan]: ../tests/clippy_env_policy_source_tests.rs

It scans every tracked Rust source, with no exemption. The contract is split
across `tests/env_policy_scan/support.rs` for the source set,
`tests/env_policy_scan/scan.rs` for the attribute and token walk,
`tests/env_policy_scan/properties.rs` for the judgement stated as properties
over generated lint names, forms and reason strings, and the test root for the
example-based judgements. The sample sources are held as `.rs.txt` files under
`tests/fixtures/env_policy_samples`, so the scan does not read its own fixtures
as offences.

The example-based tests and the property tests answer different questions. Each
example pins a route that measurement found, such as a `cfg_attr` or a
`macro_rules!` arm; the properties say that what the scan reports is decided by
the lint named and by the scope the attribute takes, and by nothing else, over
generated lint names, forms and reason strings. Reason strings are generated
with spaces, commas and parentheses, because a parenthesis inside a reason
defeated the text scan this contract replaced.

The hygiene lints `clippy::allow_attributes` and
`clippy::allow_attributes_without_reason` are not protected. They stop an
item-scoped `#[allow]` lowering the deny, which mattered while nothing read the
sources; now that an `allow` of the policy lint is reported wherever it sits,
suppressing them buys nothing, and protecting them would reject reasoned
suppressions of unrelated lints. An `#[allow(clippy::disallowed_methods)]`
beneath an enclosing `#[expect(clippy::allow_attributes, ..)]` is still
reported.

An attribute whose body is a macro metavariable is refused rather than
resolved. A `macro_rules!` arm writing `#[$attr]`, invoked as
`forward!(allow(clippy::disallowed_methods))`, silences the policy lint with no
diagnostic of any kind, and neither half is visible to a scan: `#[$attr]` does
not parse as an attribute body, and the invocation carries no `#`. Only the
shapes that could bear on the policy are refused, those whose body begins with
`$`, or with `allow`, `expect` or `cfg_attr`; `#[doc = $doc]` and
`#[derive($trait)]` are left alone. Write the lint into the attribute rather
than passing it in.

The sources are parsed with `syn` rather than searched. A text scan cannot
follow `#[cfg_attr(<any condition>, allow(...))]`, which Clippy honours, cannot
tell an attribute from attribute-shaped text in a string literal or a doc
comment, and is defeated by a space before the parenthesis or a parenthesis
inside a `reason`. Lint paths are compared rather than matched as substrings, so
`clippy::alloc_instead_of_core` is not read as `clippy::all`, and raw
identifiers are unwrapped first, so `clippy::r#style` cannot slip past as a
different name.

`expect` is judged by scope rather than waved through. An item-scoped
`#[expect(..., reason = "...")]` at a composition root is the sanctioned form:
it covers one item, still reports the lint everywhere else, and warns once that
site grows a seam. A crate-scoped `#![expect(...)]` is a different thing
wearing the same clothes. One matching call fulfils it for the whole crate, so
every other call is silenced and no unfulfilled-expectation warning is raised.
Write the item-scoped form.

Four packages do not yet inherit the workspace lint table, so they deny
`disallowed_methods` in their own manifests, together with `allow_attributes`
and `allow_attributes_without_reason`. Those two matter: an item-scoped
`#[allow(clippy::disallowed_methods)]` lowers a deny, so without them the
policy would be bypassable in exactly the packages that carry it locally. Issue
124 folds all three into `[lints] workspace = true`.

## Configuration dependency

`wildside-cli` layers its subcommand settings with OrthoConfig 0.12.0. The
`ingest` and `solve` argument structs derive `OrthoConfig` with the `WILDSIDE`
prefix, and `SubcmdConfigMerge::load_and_merge` merges four tiers: the struct
defaults; the selected configuration files (the home `.wildside.toml`, the
first existing XDG `wildside/config.toml` per enabled extension, and the local
project `.wildside.toml`, merged in that order); the
`WILDSIDE_CMDS_<COMMAND>_<FIELD>` environment variables; and explicit
command-line values. The environment and file spellings are part of the public
CLI contract; the design record is
[the library architecture](wildside-engine-design/04-library-architecture.md).

The loader derives its namespace from Clap's command name, which defaults to
the Cargo package name. Each argument struct therefore carries an explicit
`#[command(name = ...)]`; removing it would silently redirect the loader to
`wildside-cli` and break the documented variables.

`wildside-cli/src/tests/config_layering/` pins the precedence matrix and the
environment names with an injected `MapEnv`, and
`wildside-cli/tests/config_cli.rs` pins the binary's exit status and stream
contracts in child processes. Prefer those seams over process-environment
mutation.

## CodeScene coverage publication

Main owns CodeScene. `.github/workflows/coverage-main.yml` is the one
publisher: on each push to `main` it measures coverage, writes the ratchet
baseline, and uploads the report. Pull requests measure coverage in `ci.yml`
and ratchet it against that baseline, but never contact CodeScene. The shared
uploader verifies the `cs-coverage` archive against a committed digest, so the
artefact is pinned. What cannot be pinned is the CodeScene API the tool calls,
and the tool refuses to run when that API's answers change shape. Moving the
call to `main` keeps such a change off every pull request's critical path.

- The pull-request lane sets `with-ratchet: 'true'` and
  `publish-artefact: 'false'`, and holds no CodeScene step, client, host, or
  credential. The rule covers every workflow a pull request can start,
  including local reusable workflows those workflows call and local composite
  actions their steps run, which execute in the caller's job.
- `ci.yml` also runs on a push to `main`, so its coverage step is guarded to
  `github.event_name == 'pull_request'`. Unguarded, it would write a second
  ratchet baseline on every push.
- The publisher's check step runs one exact command,
  `echo "available=${{ secrets.CS_ACCESS_TOKEN != '' }}" >> "$GITHUB_OUTPUT"`.
  The upload step runs only when that output is `true` and the ref is
  `refs/heads/main`, and passes the secret straight to the uploader's
  `access-token` input. No `env` block holds the token, because the uploader is
  a composite action that hands its step's `env` to the nested steps it runs.
- The publisher's concurrency group is `coverage-main-${{ github.ref }}`, never
  cancelled. Runs for `main` never overlap, and a newer trigger replaces an
  older pending run rather than queueing behind it. GitHub does not promise to
  start runs in trigger order, so this does not guarantee commit order. A
  manual re-run of an older run keeps its SHA and its run id: it republishes
  that commit's coverage to CodeScene, but replaces no ratchet baseline unless
  the original run saved none.
- Merges made by the Dependabot automerge workflow with `GITHUB_TOKEN` fire no
  push, so they reach the publisher only through a later push or a dispatch.
- A dispatch that replaces a pending push uploads the same or a newer commit.
  generate-coverage saves the baseline only on a push, so the baseline can lag
  by more than one commit until a later push saves it.

`make test-workflow-contracts` holds this shape over the repository's own
workflows and local actions by running `cv005-contracts check`, the shared
contract library in `leynos/shared-actions` (`packages/cv005-contracts`), from
a full commit named by `CV005_CONTRACTS_REF` in the Makefile. A fix to the
rules is therefore a pin bump. The repository's only parameter is `repository`
in `.github/cv005.toml`. The library's own suite proves each rule refuses the
shape it exists to refuse, so this repository keeps no copy of the readers or
the refusal cases. Workflows are read strictly: a duplicate key, or a workflow
declaring both a quoted and an unquoted `on` key, is refused rather than
silently resolved, and a reading failure exits 2 rather than passing. The
remaining contracts in `tests/workflow_contracts` run under pytest in the same
target.

## The default test selection runs once per event

The coverage run is the one run of the default test selection. On a pull
request it is the coverage step in `ci.yml`, and on a push to `main` it is
`coverage-main.yml`. Both run nextest over the workspace with
`--features test-support`, which is everything `make test` selects except the
bench targets: 385 of its 388 tests at a37e992. The `build` job therefore runs
`make test-benches`, the three `wildside-solver-vrp` Criterion bench cases,
rather than `make test`, which ran the other 385 a second time on every event.

`make test-benches` passes `--benches` with the filter `kind(bench)`, because
`--benches` also selects every library, whose `bench` setting defaults to true.
The feature-matrix legs still run `make test`, each with a feature set of its
own; that is the matrix's purpose, not a repeat.

`tests/workflow_contracts/suite_runs_once_test.py` holds the split. `build`
runs no whole-suite command and runs the bench step on every event. The recipe
is exact and uses `make test`'s features. Both coverage steps keep those
features and leave `all-targets` off, so the bench step does not repeat them.
No feature-matrix leg keeps the default configuration: each leg either passes
`--no-default-features` or `--all-features`, or enables a feature outside the
defaults and `test-support`.

## Workflow pins and Dependabot

Dependabot owns the upgrade of GitHub Actions and reusable workflows, including
calls into `leynos/shared-actions`. Contract tests that assert a caller's exact
commit SHA create a lockstep dependency: every time Dependabot opens a bump PR,
the test fails until a human edits the pinned constant to match. That defeats
the purpose of automated dependency updates and turns a routine bump into a
manual chore.

Contract tests may still verify the *shape* of a reusable-workflow caller. They
must not verify the specific SHA value.

- Do assert the workflow references the correct reusable workflow path.
- Do assert the ref is pinned to a full 40-character commit SHA, not a
  mutable branch such as `main` or `rolling`.
- Do assert the expected `on:` triggers, least-privilege `permissions:`, and
  the inputs the caller relies on.
- Do not hard-code the current SHA value as an expected string. Match it with
  a pattern instead.
- Do not fail a test purely because Dependabot bumped the pinned SHA.

```python
import re

SHA_RE = re.compile(r"^[0-9a-f]{40}$")


def test_uses_pinned_full_sha(caller_step):
    ref = caller_step["uses"].split("@")[-1]
    assert SHA_RE.match(ref), f"expected a 40-hex commit SHA, got {ref!r}"
```

If a workflow's behaviour genuinely depends on a feature only present from a
particular commit onwards, express that as a comment or a changelog note, not
as a test assertion on the SHA string.

## Mutation-testing workflow contract tests

This repository runs scheduled, informational mutation testing through a thin
caller workflow, [`.github/workflows/mutation-testing.yml`](../.github/workflows/mutation-testing.yml),
which delegates to the shared reusable workflow
`leynos/shared-actions/.github/workflows/mutation-cargo.yml`. The heavy lifting
— running `cargo-mutants`, sharding, and summarizing survivors — lives in
`shared-actions`; this repository carries only declarative configuration. The
run is **informational only**: it never gates a pull request. Survivors are
reported through the job summary and downloadable artefacts so they can be
triaged into tests, not enforced as a blocking check.

The workflow runs in two modes. A **daily schedule** fires a change-scoped run
that mutates only the source files touched within the detection window, so
quiet days are cheap no-ops. A **manual dispatch** (the Actions "Run workflow"
control) mutates the whole workspace, fanned out across shards; select a
branch in that control to exercise a feature branch.

The caller passes a small set of configuration inputs, each carrying intent:

- `paths` — the change-detection globs that decide whether a scheduled run has
  anything to mutate. Because the workspace members (`wildside-cli`,
  `wildside-core`, `wildside-data`, `wildside-fs`, `wildside-scorer`,
  `wildside-solver-ortools`, `wildside-solver-vrp`) live beside the root crate
  rather than under a shared `crates/` directory, each member directory is
  listed explicitly alongside `src/`.
- `exclude-globs` — feature-gated test-support and benchmark scaffolding
  (`test_support.rs`, `bench_support.rs`) whose surviving mutants are noise
  rather than genuine test gaps, kept out of the survivors table.
- `extra-args` — arguments forwarded to `cargo-mutants` (here
  `--features test-support --test-workspace=true`) so the mutation run
  matches the CI baseline. `--features test-support` matches `make test`,
  which compiles the shared test-double scaffolding; `--test-workspace=true`
  runs the whole workspace's test suite against each mutant rather than only
  the mutated package's own tests, so crates that are covered indirectly by a
  dependent crate's tests do not report false survivors.

The `uses:` reference pins the shared workflow to a full 40-character commit
SHA rather than a branch or tag, so a force-push upstream cannot silently
change what runs here. The contract test asserts only that the pin is a full
commit SHA, not a particular value, so Dependabot bumps it automatically
without any accompanying test edit. The `with:` block is checked differently:
it is compared for exact equality against a hard-coded expected mapping, so
adding, removing, or editing any input requires updating the test alongside
the workflow in the same change.

Because the caller is configuration rather than code, a contract test pins
the shape it must uphold, failing the pull request when the caller drifts —
repointing the pin at a branch, widening the token scope, or dropping a
configuration input — rather than letting the breakage surface only in a
scheduled run. Run it locally with `make test-workflow-contracts`. The test,
[`tests/workflow_contracts/mutation_testing_test.py`](../tests/workflow_contracts/mutation_testing_test.py),
validates:

- the `uses:` reference targets `mutation-cargo.yml` pinned to a full commit
  SHA;
- job permissions are exactly `contents: read` and `id-token: write`, and the
  workflow-level default token scope is empty;
- `concurrency` serializes runs per ref (`mutation-testing-${{ github.ref }}`)
  without cancelling one in progress;
- the triggers keep the daily 04:20 UTC schedule and a plain
  `workflow_dispatch` with no legacy branch input; and
- the `with:` block carries exactly the expected `paths`, `exclude-globs`,
  and `extra-args` values described above.

[^1]: <https://github.com/leynos/shared-actions/tree/main/.github/actions/setup-rust>

## YAML lint

`make lint` runs `make yamllint` and `make actionlint` as prerequisites.
`make yamllint` runs `yamllint --strict` over every tracked `.yml` and `.yaml`
file, reading `.yamllint.yml`, which extends the estate base
`.yamllint-estate.yml` (a verbatim copy of the concordat canon; do not edit
it). The base ignores Helm chart templates (`**/charts/**/templates/`), so a
tracked file there is passed to yamllint but not checked, and a local `ignore`
in `.yamllint.yml` replaces that entry rather than adding to it. Run it from
the repository root, because yamllint resolves `extends` against the current
directory. `make actionlint` checks the GitHub Actions workflows, accepting the
runner labels in `.github/actionlint.yaml`, and runs ShellCheck over their Bash
and `sh` `run:` scripts when it is on `PATH` (it skips PowerShell steps).

Install the tools locally at the versions CI uses:
`uv tool install yamllint==1.38.0`, and the `actionlint` 1.7.12 and
`shellcheck` 0.11.0 release binaries (a package manager's builds can differ and
change what the lint reports). CI installs the same pinned versions with the
`install-yaml-lint` action of `leynos/shared-actions` before it runs
`make lint`. The `YAMLLINT` and `ACTIONLINT` variables name the commands when
they are not on `PATH`.
