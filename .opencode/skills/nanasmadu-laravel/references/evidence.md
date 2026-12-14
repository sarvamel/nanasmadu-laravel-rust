# Evidence

## Scope boundary

- In scope: `nanasmadu-laravel` 0.1.2 (`/root/project/nanasmadu-laravel-rust`) source, tests,
  migrations, Cargo/lock, CI, README/docs, and skill at `.opencode/skills/nanasmadu-laravel/`.
- Out of scope: changing source/tests/Cargo manifests/gates; fixing code drift; committing/pushing.
- No `AGENTS.md` or `AGENT.md` found in package.

## Sources read

- `Cargo.toml`, `Cargo.lock` (versions), `CHANGELOG.md`, `justfile`, `.github/workflows/ci.yml`.
- `README.md`, `docs/{introduction,installation,usage,architecture,brand,releasing}.md`.
- `src/{lib,provider,error,events,integration}.rs`, `src/models/*.rs`,
  `src/services/catalog/*.rs`, `src/support/*.rs`.
- `database/migrations/*.rs`, `tests/{catalog,integration,common}.rs`.

## Coverage ledger

| Area | Covered | Evidence |
| --- | --- | --- |
| Public API/exports | Yes | `src/lib.rs` |
| Catalog operations | Yes | `src/services/catalog/*.rs` |
| Price resolution rules | Yes | `src/services/catalog/resolve_price.rs`, `src/services/catalog/set_price.rs` |
| Menu | Yes | `src/services/catalog/menu.rs` |
| Events | Yes | `src/events.rs`, `src/services/catalog/create_item.rs`, `src/services/catalog/add_variant.rs` |
| Consumer integration | Yes | `src/integration.rs`, `src/services/catalog/integration.rs`, integration test |
| Models/migrations | Yes | models + migrations |
| Errors | Yes | `src/error.rs`, `docs/errors.md` |
| CI/drivers/MSRV | Yes | workflow/Cargo.toml |
| Probes | Yes (local sqlite/fmt/clippy/doc) | probe log |
| Postgres/MySQL runtime | Not run locally | CI jobs cover |

## Evidence table

| Claim | Anchor |
| --- | --- |
| Package/lib/MSRV | `Cargo.toml:1-5`, `Cargo.toml:22-24` |
| Provider registers migrations only | `src/provider.rs:4-15` |
| Public exports include integration/events | `src/lib.rs:46-55` |
| NanasResult alias | `src/error.rs:1-2` |
| Price specificity and window filter | `src/services/catalog/resolve_price.rs` |
| Menu filters active rows and resolvable prices | `src/services/catalog/menu.rs` |
| Create_item dispatches ItemCreated | `src/services/catalog/create_item.rs` |
| Add_variant dispatches VariantCreated | `src/services/catalog/add_variant.rs` |
| Integration traits/IDs/columns | `src/integration.rs` |
| Events | `src/events.rs` |
| Six tables and migration | `database/migrations/2027_01_10_000200_nanasmadu_create_catalog_tables.rs` |

## Drift table

| ID | Status | Detail |
| --- | --- | --- |
| D-001 | fixed in docs pass | README and docs were Indonesian; rewritten in English. |
| D-002 | fixed in docs pass | Usage, architecture, errors, and compatibility docs were missing; added. |
| D-003 | fixed in docs pass | The skill and its references were missing; added. |
| D-004 | open | No `AGENTS.md` or `AGENT.md` in the package. |
| D-005 | open | Only `create_item` and `add_variant` dispatch events. |
| D-006 | open | The provider registers migrations and discovery; it registers no singleton. |
| D-007 | open | `NanasError` has no HTTP status mapping. |
| D-008 | open | No scheduled price expiry job; resolution checks the window at query time. |

## Probe log

Run from `/root/project/nanasmadu-laravel-rust` on 2026-12-15.

| Probe | Command | Result |
| --- | --- | --- |
| Format | `cargo fmt --all -- --check` | pass, exit 0 (`/tmp/opencode/nanasmadu-probes.log`) |
| Clippy | `cargo clippy -p nanasmadu-laravel --all-targets --features sqlite -- -D warnings` | pass (see log) |
| Tests (all targets) | `cargo test -p nanasmadu-laravel --all-targets --features sqlite` | 14 catalog + 2 integration = 16 passed (see log) |
| Doctests | `cargo test -p nanasmadu-laravel --doc --features sqlite` | 2 passed (see log) |
| Anchor/link probe | `bash /tmp/opencode/nanasmadu-anchor-probe.sh` | pass |
| Markdown lint | `npx --yes markdownlint-cli2@0.23.2 --no-globs --config /root/project/manifesting/.markdownlint-cli2.yaml <files>` | pass |

## Decision log

- Followed the established per-package docs+skill structure; no new shapes invented.
- Rewrote the Indonesian README, introduction, and installation in English; added the missing
  usage, architecture, errors, and compatibility docs without changing source.
- Recorded no `AGENTS.md` or `AGENT.md`.
- Did not run postgres, mysql, or the playground locally (CI covers them).
- Did not commit or push.

## Delivery report

Target: `nanasmadu-laravel` 0.1.2 (`6a9411f`), Rust 1.99, edition 2024, analyzed 2026-12-15.
Docs: `README.md`, `docs/{introduction,installation,usage,architecture,errors,compatibility}.md`.
Skill: `.opencode/skills/nanasmadu-laravel/` (SKILL.md + api, recipes, errors-and-pitfalls,
internals, compatibility, evidence).
Checks run: fmt, clippy, tests (16), doctests (2), anchor probe, markdownlint. All passed.
Checks not run: postgres/mysql/playground (CI covers).
Target status: branch `docs/package-readme-and-docs`, uncommitted; not pushed.
