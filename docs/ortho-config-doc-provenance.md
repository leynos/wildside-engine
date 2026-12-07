# OrthoConfig documentation provenance

This record identifies the authoritative OrthoConfig documentation imported for
the migration from `ortho_config` v0.6.0 to v0.12.0, and maps the relative
links in those documents to their upstream targets. The imported files are
copies, not repository-authored documentation; do not edit their prose, links,
or table formatting.

Start at the [OrthoConfig documentation index](ortho-config-documentation.md)
for working local links to each imported document.

## Source identity

- Repository: <https://github.com/leynos/ortho-config>
- Annotated tag: `v0.12.0`
- Tag object: `33317381aeab22b4639aa1733658b1c23e2baa2a`
- Peeled commit: `00d273c3bf3fa0b8009195c67be354df907c4a41`
- Commit subject: `Prepare OrthoConfig v0.12.0 (#778)`

The tag was resolved locally with `git rev-parse 'v0.12.0^{}'`; the peeled
commit matches the object recorded on
[issue #267](https://github.com/leynos/wildside-engine/issues/267).

## Imported files

| Upstream path                     | Destination path                               | SHA-256                                                            |
| --------------------------------- | ---------------------------------------------- | ------------------------------------------------------------------ |
| `docs/users-guide.md`             | `docs/ortho-config-users-guide.md`             | `cf9bfb6f8d1b51a6153cca43d1c3b11d1ce9078a62e1163e7d889772bd5e7eaf` |
| `docs/v0-7-0-migration-guide.md`  | `docs/ortho-config-v0-7-0-migration-guide.md`  | `d5692d45a784a5e148f6a4244eae46a649068ee26422309e2c9095daaabd106d` |
| `docs/v0-9-0-migration-guide.md`  | `docs/ortho-config-v0-9-0-migration-guide.md`  | `c174c424f91c055201d6a8ec644b0a3b2c7aa681ffbd052d9d6152d78eb2f49d` |
| `docs/v0-10-0-migration-guide.md` | `docs/ortho-config-v0-10-0-migration-guide.md` | `b5331aa6cfcc07b3dcd188c620db98d0a1a1f13b0c8ef96d88913d701bca25bf` |
| `docs/v0-11-0-migration-guide.md` | `docs/ortho-config-v0-11-0-migration-guide.md` | `b19d19d05c644829585e5e78f7972d7d68487ff35501695890ea4fddad5f98da` |
| `docs/v0-12-0-migration-guide.md` | `docs/ortho-config-v0-12-0-migration-guide.md` | `1df1d8a62835f0208af65ea88121fb4c6a8a2c174bfe1e8a679077a9d77447e1` |

The checksums were verified after import with:

```sh
sha256sum docs/ortho-config-users-guide.md \
  docs/ortho-config-v0-7-0-migration-guide.md \
  docs/ortho-config-v0-9-0-migration-guide.md \
  docs/ortho-config-v0-10-0-migration-guide.md \
  docs/ortho-config-v0-11-0-migration-guide.md \
  docs/ortho-config-v0-12-0-migration-guide.md
```

## Retained historical guide

The previously imported users' guide occupied
`docs/ortho-config-users-guide.md`. It was moved to
`docs/ortho-config-v0-6-0-users-guide.md` before the v0.12.0 copy replaced it,
so the historical guide remains available without masquerading as current
documentation.

Treat the retained copy as a historical snapshot, not as a v0.6.0 contract. Its
examples name `ortho_config = "0.6.0"`, but its prose had already absorbed
later changes: it describes the `serde-saphyr` YAML 1.2 provider, which the
v0.9.0 release introduced. Read the retained guide for historical context and
follow the imported v0.12.0 users' guide for current behaviour.

## Relative link mapping

The imported documents keep their original relative links. Resolve them as
follows.

| Link target in the imported document | Resolves to                                                                  |
| ------------------------------------ | ---------------------------------------------------------------------------- |
| `users-guide.md`                     | `docs/ortho-config-users-guide.md`                                           |
| `v0-7-0-migration-guide.md`          | `docs/ortho-config-v0-7-0-migration-guide.md`                                |
| `v0-9-0-migration-guide.md`          | `docs/ortho-config-v0-9-0-migration-guide.md`                                |
| `v0-10-0-migration-guide.md`         | `docs/ortho-config-v0-10-0-migration-guide.md`                               |
| `v0-11-0-migration-guide.md`         | `docs/ortho-config-v0-11-0-migration-guide.md`                               |
| `v0-12-0-migration-guide.md`         | `docs/ortho-config-v0-12-0-migration-guide.md`                               |
| `developers-guide.md`                | Upstream OrthoConfig `docs/developers-guide.md`; not this repository's guide |
| `cargo-orthohelp-api-guide.md`       | Upstream `docs/cargo-orthohelp-api-guide.md`; not imported                   |
| `cargo-orthohelp-design.md`          | Upstream `docs/cargo-orthohelp-design.md`; not imported                      |
| `adrs/*.md`                          | Upstream `docs/adrs/`; not imported                                          |
| `../CHANGELOG.md`                    | Upstream `CHANGELOG.md`                                                      |
| `../README.md`                       | Upstream `README.md`                                                         |
| `../ortho_l10n/README.md`            | Upstream `ortho_l10n/README.md`                                              |
| `../examples/hello_world/`           | Upstream `examples/hello_world/`                                             |

Because this repository also has its own `docs/users-guide.md` and
`docs/developers-guide.md`, a bare link must be read through this table rather
than resolved against the destination directory. In an imported document,
`users-guide.md` means `docs/ortho-config-users-guide.md`, the imported
OrthoConfig guide, not this repository's own user's guide. Likewise,
`developers-guide.md` means the upstream OrthoConfig developers' guide, not
this repository's `docs/developers-guide.md`.

The repository has no link-checking gate that requires these targets to exist
locally. They are recorded here so a reader can find the authoritative copy
without editing the imported text.

## Known upstream documentation defects

The imported text is left byte-for-byte identical to upstream. Record local
corrections here instead of editing it.

- `docs/v0-7-0-migration-guide.md` localizer example: `try_get_matches()`
  consumes the `clap::Command`, but the error handler then borrows `command`. A
  compiling adaptation uses `try_get_matches_from_mut(...)`, or keeps a clone
  for the error path.

## Updating the import

To refresh the import, resolve the intended tag, check its peeled commit, copy
the six files again, and update the table above with new checksums. Do not
apply local edits to the imported files; record any repository-specific
guidance in an authored document instead.
