---
title: Contributing
description: Build, test, document, and review changes in the grep-excel workspace.
weight: 100
---

## Before you build {#before-build}

Read the repository `AGENTS.md` and scope Cargo commands to the affected package. A bare workspace build includes the Tauri desktop member and may compile DuckDB or require system web libraries.

```bash
cargo build -p grep-excel
cargo test -p grep-excel-core
```

There is no pinned Rust toolchain file; CI uses stable. Do not switch to nightly or add a toolchain pin as part of an unrelated change.

## Verification gate {#verification}

Before submitting changes, run the same scoped gate as CI:

```bash
cargo fmt --all -- --check
cargo clippy -p grep-excel --features full -- -D warnings
cargo test -p grep-excel-core --features pdf-support,parquet-support,archive-support
cargo test -p grep-excel --features full
```

Avoid `cargo clippy --all-features`; it pulls optional GUI and bundled DuckDB work that the normal gate does not require.

## Tests and fixtures {#tests}

Core integration tests live in `crates/core/tests/`. They resolve workspace fixtures through `CARGO_MANIFEST_DIR`; follow the existing `workspace_fixture()` helper instead of assuming the current directory is the repository root.

Add behavior tests before implementation. Existing human-authored tests and golden expectations are read-only unless a maintainer explicitly approves changing them.

## Documentation {#documentation}

User-facing changes must update the English and Chinese surfaces together:

- `README.md` and `README.zh-CN.md`
- `docs/UserGuide.md` and `docs/UserGuide.zh-CN.md`
- `docs/DeveloperGuide.md` and `docs/DeveloperGuide.zh-CN.md`
- this site's paired `.md` / `.zh.md` pages

MCP interface changes must update the shared parameter structs and all tool references. Code and manifests are authoritative when an older guide disagrees.

The `[workspace.package].version` value in `Cargo.toml` is canonical. General guides should not embed the current version, and release pages are immutable snapshots. When preparing a release, add paired `docs/content/release/<version>.md` and `.zh.md` notes and link them from both release indexes.

## Build this site {#build-site}

The Oink site is a self-contained Hugo Module under `docs/`. It pins Oink `v1.8.0` and is tested with Hugo `0.170.1` and Go `1.27.4`.

From the repository root:

```bash
hugo serve -s docs

hugo -s docs --cleanDestinationDir --gc --minify \
  --environment production --printPathWarnings \
  --baseURL https://c2j.github.io/grep-excel/
```

Keep `docs/go.mod` and `docs/go.sum` committed. Generated output under `docs/public/`, caches, and local Go workspaces are ignored.

## Review checklist {#review}

- Behavior is covered by a failing-then-passing test.
- English and Chinese user-facing strings are both present.
- CLI, MCP, README, and site references agree with the implementation.
- No unrelated lockfile, desktop, fixture, or generated-output changes are included.
- The scoped fmt, clippy, and test gate is green.
